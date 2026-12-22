use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use parking_lot::Mutex;

use graphql_ide::{AnalysisHost, DocumentKind, FilePath, Language};

/// One project's analysis state. We keep a separate `AnalysisHost` per
/// project so each project's schema, documents, and lint config stay
/// isolated — files in `apps/web` don't accidentally see schemas from
/// `apps/server` and vice versa.
struct ProjectState {
    config: graphql_config::ProjectConfig,
    host: AnalysisHost,
    /// Keep the original document kind when a host supplies updated JS/TS text.
    known_files: HashMap<PathBuf, DocumentKind>,
}

#[derive(Default, PartialEq, Eq)]
pub enum FileScope {
    /// ESLint processors can submit virtual documents outside the configured globs.
    #[default]
    AllowVirtual,
    /// Oxlint visits ordinary JS/TS files too. Only check loaded GraphQL sources.
    Configured,
}

#[derive(Default)]
pub struct NapiAnalysisHost {
    scope: FileScope,
    /// Per-project analysis state. Empty until `init_from_config` runs.
    projects: Vec<ProjectState>,
    /// Workspace root resolved from the config file's parent directory.
    /// Used to make file paths relative for `ProjectConfig::matches_file`.
    workspace_root: PathBuf,
}

static HOST: OnceLock<Mutex<NapiAnalysisHost>> = OnceLock::new();

pub fn get_host() -> &'static Mutex<NapiAnalysisHost> {
    HOST.get_or_init(|| Mutex::new(NapiAnalysisHost::default()))
}

impl NapiAnalysisHost {
    pub fn configured(config_path: &Path) -> anyhow::Result<Self> {
        let mut host = Self {
            scope: FileScope::Configured,
            ..Self::default()
        };
        host.init_from_config(config_path)?;
        Ok(host)
    }

    pub fn init_from_config(&mut self, config_path: &Path) -> anyhow::Result<()> {
        // Reset host state so a second init for a *different* config doesn't
        // leave the prior project's schema/documents resident. The JS adapter
        // calls `init` once per resolved config path, so monorepos with
        // multiple configs (and parity tests that spin up many throwaway
        // projects in a single process) need each init to start fresh.
        self.projects.clear();

        let config = graphql_config::load_config(config_path)?;
        let base_dir = config_path.parent().unwrap_or_else(|| Path::new("."));
        self.workspace_root = canonicalize_or(base_dir);

        for (name, project) in config.projects() {
            let mut host = AnalysisHost::new();

            if let Some(lint_value) = project.lint() {
                let lint_config = serde_json::from_value::<graphql_linter::LintConfig>(lint_value)?;
                if let Err(e) = lint_config.validate() {
                    return Err(anyhow::anyhow!(
                        "Invalid lint configuration in project '{name}':\n\n{e}"
                    ));
                }
                host.set_lint_config(lint_config);
            }

            // Files matched by the project's `documents:` config are explicit
            // GraphQL sources, so a bare `gql` tag without an `import` should
            // still be extracted (issue #1035). User overrides come from
            // `extensions.graphql-analyzer.extractConfig` (or its `pluckConfig`
            // alias). Conflict between the two is a config error.
            let extract_value = project
                .extract_config()
                .map_err(|e| anyhow::anyhow!("Invalid extract config in project '{name}': {e}"))?;
            let extract_config = graphql_extract::resolve_for_documents(extract_value.as_ref());
            host.set_extract_config(extract_config);

            let mut known_files = HashMap::new();
            let schema_result = host.load_schema_hosts(project, base_dir)?;
            if self.scope == FileScope::Configured {
                anyhow::ensure!(
                    schema_result.pending_introspections.is_empty(),
                    "Project '{name}' requires remote introspection. Use a local schema."
                );
                anyhow::ensure!(
                    !schema_result.has_no_user_schema(),
                    "No local schema files loaded for project '{name}'"
                );
            }
            for path in &schema_result.loaded_paths {
                known_files.insert(canonicalize_or(path), DocumentKind::Schema);
            }

            let extract_config = host.get_extract_config();
            let (loaded, _result) =
                host.load_documents_from_config(project, base_dir, &extract_config);
            for file in &loaded {
                if let Some(path) = file_path_to_pathbuf(&file.path) {
                    known_files.insert(canonicalize_or(&path), file.document_kind);
                }
            }

            self.projects.push(ProjectState {
                config: project.clone(),
                host,
                known_files,
            });
        }

        if self.projects.is_empty() {
            return Err(anyhow::anyhow!("No projects found in config"));
        }

        Ok(())
    }

    pub fn extract_config(&self) -> graphql_extract::ExtractConfig {
        // Extract config is only used for embedded-GraphQL extraction in the
        // processor, before any per-file routing happens. Use the first
        // project's config — projects in a single workspace typically share
        // pluck conventions, and a stricter API would force the processor to
        // know which file it's looking at before extracting.
        self.projects
            .first()
            .map_or_else(graphql_extract::ExtractConfig::default, |p| {
                p.host.get_extract_config()
            })
    }

    pub fn lint_file(
        &mut self,
        path: &str,
        source: &str,
        overrides: Option<HashMap<String, graphql_linter::LintRuleConfig>>,
    ) -> Vec<graphql_ide::Diagnostic> {
        let file_path = FilePath::new(graphql_ide::path_to_file_uri(Path::new(path)));
        let canonical = canonicalize_or(Path::new(path));

        let Some(project_idx) = self.project_for_file(&canonical) else {
            // No project claims this file. Return empty rather than guessing
            // — emitting a diagnostic from the wrong project's schema would
            // be worse than emitting none.
            return Vec::new();
        };
        let project = &mut self.projects[project_idx];

        let kind = project.known_files.get(&canonical).copied();
        if self.scope == FileScope::Configured && kind.is_none() {
            return Vec::new();
        }
        let language = Language::from_path(Path::new(path)).unwrap_or(Language::GraphQL);
        if self.scope == FileScope::Configured || kind.is_none() || language.requires_extraction() {
            project.host.add_file(
                &file_path,
                source,
                language,
                kind.unwrap_or(DocumentKind::Executable),
            );
        }

        // Apply per-call rule overrides on top of the persistent config for
        // the duration of this lint call, then restore. ESLint passes per-
        // rule options through `rules: { rule: [severity, options] }` and
        // the shim forwards them here so they take precedence over whatever
        // `.graphqlrc.yaml` provided. Restoration keeps subsequent calls
        // (and other consumers of the same host) on the persistent config.
        let restore = if let Some(overrides) = overrides.filter(|m| !m.is_empty()) {
            let original = project.host.lint_config();
            let merged = (*original).clone().with_overrides(overrides);
            project.host.set_lint_config(merged);
            Some(original)
        } else {
            None
        };

        let diagnostics = {
            let snapshot = project.host.snapshot();
            snapshot.all_diagnostics_for_file(&file_path)
        };

        if let Some(original) = restore {
            project.host.set_lint_config((*original).clone());
        }

        diagnostics
    }

    /// Only virtual documents may fall back to the sole project when no
    /// configured globs match.
    fn project_for_file(&self, canonical: &Path) -> Option<usize> {
        for (idx, p) in self.projects.iter().enumerate() {
            if p.config.matches_file(canonical, &self.workspace_root) {
                return Some(idx);
            }
        }
        if self.scope == FileScope::Configured {
            return None;
        }
        let unconstrained: Vec<usize> = self
            .projects
            .iter()
            .enumerate()
            .filter(|(_, p)| !p.config.has_file_constraints())
            .map(|(i, _)| i)
            .collect();
        if unconstrained.len() == 1 {
            return Some(unconstrained[0]);
        }
        // Single-project default: even if it has constraints, treat it as
        // the catch-all (matches the legacy single-project behavior where
        // any unmatched file still got linted against the only project).
        if self.projects.len() == 1 {
            return Some(0);
        }
        None
    }
}

/// Canonicalize for stable equality in `known_files`. Falls back to the input
/// path when the file doesn't exist on disk (e.g., virtual paths from tests).
fn canonicalize_or(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

fn file_path_to_pathbuf(fp: &FilePath) -> Option<PathBuf> {
    let s = fp.as_str();
    let rest = s.strip_prefix("file://").unwrap_or(s);
    // On Windows, `file:///C:/foo` leaves `/C:/foo` after the strip — drop the
    // extra leading slash so `C:/foo` round-trips as a valid path.
    if cfg!(windows) && rest.starts_with('/') && rest.len() > 3 && rest.as_bytes()[2] == b':' {
        Some(PathBuf::from(&rest[1..]))
    } else {
        Some(PathBuf::from(rest))
    }
}
