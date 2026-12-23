use crate::{Diagnostic, DiagnosticRange, GraphQLAnalysisDatabase, Position, Severity};
use apollo_compiler::diagnostic::ToCliReport;
use apollo_compiler::parser::{FileId, Parser};
use apollo_compiler::validation::DiagnosticList;
use std::collections::HashMap;
use std::sync::Arc;

/// Diagnostics grouped by file URI
pub type DiagnosticsByFile = Arc<HashMap<Arc<str>, Vec<Diagnostic>>>;

/// Result of merging schema files - includes both the schema (if valid) and any diagnostics
#[derive(Clone, Debug, PartialEq)]
pub struct MergedSchemaResult {
    /// The merged schema, if validation succeeded
    pub schema: Option<Arc<apollo_compiler::Schema>>,
    /// Validation diagnostics grouped by file URI
    pub diagnostics_by_file: DiagnosticsByFile,
}

// A single host file can contribute several blocks with the same URI.
// Each AST has its own Apollo file ID, so retain its exact host offset.
type EmbeddedSources = HashMap<FileId, (Arc<graphql_syntax::LineIndex>, usize)>;

fn collect_apollo_diagnostics(
    errors: &DiagnosticList,
    embedded: &EmbeddedSources,
) -> HashMap<Arc<str>, Vec<Diagnostic>> {
    let mut diagnostics_by_file: HashMap<Arc<str>, Vec<Diagnostic>> = HashMap::new();

    for apollo_diag in errors.iter() {
        let Some(location) = apollo_diag.error.location() else {
            tracing::debug!(error = %apollo_diag.error, "Schema merge error without file location");
            continue;
        };
        let Some(source) = apollo_diag.sources.get(&location.file_id()) else {
            continue;
        };
        let file_uri = Arc::from(source.path().to_string_lossy().to_string());

        let range = if let Some((index, offset)) = embedded.get(&location.file_id()) {
            DiagnosticRange::from_block_offsets(
                index,
                *offset,
                location.offset(),
                location.end_offset(),
            )
        } else if let Some(loc_range) = apollo_diag.line_column_range() {
            DiagnosticRange {
                start: Position {
                    line: loc_range.start.line.saturating_sub(1) as u32,
                    character: loc_range.start.column.saturating_sub(1) as u32,
                },
                end: Position {
                    line: loc_range.end.line.saturating_sub(1) as u32,
                    character: loc_range.end.column.saturating_sub(1) as u32,
                },
            }
        } else {
            DiagnosticRange::default()
        };

        let message: Arc<str> = Arc::from(apollo_diag.error.to_string());

        diagnostics_by_file
            .entry(file_uri)
            .or_default()
            .push(Diagnostic {
                severity: Severity::Error,
                message,
                range,
                source: "validation".into(),
                code: crate::validation::validation_rule(apollo_diag.error.unstable_error_name())
                    .map(Arc::from),
                message_id: None,
                fix: None,
                suggestions: Vec::new(),
                help: None,
                url: None,
                tags: Vec::new(),
            });
    }

    diagnostics_by_file
}

/// Merge all schema files into a single `apollo_compiler::Schema` and collect validation errors.
///
/// This is the primary function for schema merging. It returns both the merged schema
/// and any validation diagnostics, grouped by file URI for efficient per-file lookup.
///
/// This query depends ONLY on schema file IDs and their content, not document files.
/// Changing document files will not invalidate this query.
///
/// Validation includes:
/// - Interface implementation validation (types must implement all interface fields)
/// - Union member validation (union members must be object types)
/// - Type reference validation
/// - Duplicate definition detection
#[salsa::tracked(returns(clone))]
pub fn merged_schema_with_diagnostics(
    db: &dyn GraphQLAnalysisDatabase,
    project_files: graphql_base_db::ProjectFiles,
) -> MergedSchemaResult {
    tracing::debug!("merged_schema: Starting schema merge with diagnostics");

    // When a resolved schema is configured, merge only those files (the
    // build-generated schema is already complete; source files may be
    // intentionally incomplete).
    let resolved_ids = project_files.resolved_schema_file_ids(db).ids(db);
    if !resolved_ids.is_empty() {
        // Include builtins from source schema IDs + resolved files
        let source_ids = project_files.schema_file_ids(db).ids(db);
        let mut combined: Vec<graphql_base_db::FileId> = source_ids
            .iter()
            .copied()
            .filter(|fid| {
                graphql_base_db::file_lookup(db, project_files, *fid).is_some_and(|(_, meta)| {
                    let uri = meta.uri(db);
                    uri.as_str().ends_with("schema_builtins.graphql")
                        || uri.as_str().ends_with("client_builtins.graphql")
                })
            })
            .collect();
        combined.extend(resolved_ids.iter().copied());
        return build_merged_schema(db, project_files, &combined);
    }

    let schema_ids = project_files.schema_file_ids(db).ids(db);
    build_merged_schema(db, project_files, &schema_ids)
}

/// Build a merged schema from the given file IDs and return validation diagnostics.
fn build_merged_schema(
    db: &dyn GraphQLAnalysisDatabase,
    project_files: graphql_base_db::ProjectFiles,
    schema_ids: &[graphql_base_db::FileId],
) -> MergedSchemaResult {
    tracing::debug!(schema_file_count = schema_ids.len(), "Found schema files");

    // Check if we have any user schema files (excluding builtins)
    let has_user_schema = schema_ids.iter().any(|file_id| {
        if let Some((_, metadata)) = graphql_base_db::file_lookup(db, project_files, *file_id) {
            let uri = metadata.uri(db);
            !uri.as_str().ends_with("client_builtins.graphql")
                && !uri.as_str().ends_with("schema_builtins.graphql")
        } else {
            false
        }
    });

    if !has_user_schema {
        tracing::debug!("No user schema files found in project - returning empty result");
        return MergedSchemaResult {
            schema: None,
            diagnostics_by_file: Arc::new(HashMap::new()),
        };
    }

    let mut builder = apollo_compiler::schema::SchemaBuilder::new().adopt_orphan_extensions();

    let mut embedded = EmbeddedSources::new();
    for file_id in schema_ids {
        let Some((content, metadata)) = graphql_base_db::file_lookup(db, project_files, *file_id)
        else {
            continue;
        };
        let uri = metadata.uri(db);

        if metadata.requires_extraction(db) {
            let parse = graphql_syntax::parse(db, content, metadata);

            let index = graphql_syntax::line_index(db, content);
            for doc in parse.documents() {
                for &id in doc.ast.sources.keys() {
                    embedded.insert(id, (Arc::clone(&index), doc.byte_offset));
                }
                // Syntax errors already come from the original parse. Reusing
                // its AST keeps locations in the same coordinate space as lint.
                builder = builder.add_ast(doc.ast);
            }
        } else {
            tracing::debug!(uri = ?uri, "Adding schema file to merge");
            let ast = graphql_syntax::standalone_ast(db, content, metadata);
            if ast.has_errors {
                // A partial AST alone would lose the compiler's syntax diagnostics.
                Parser::new().parse_into_schema_builder(
                    content.text(db).as_ref(),
                    uri.as_str(),
                    &mut builder,
                );
            } else {
                builder = builder.add_ast(&ast.document);
            }
        }
    }

    match builder.build() {
        Ok(schema) => {
            // SchemaBuilder::build() is lenient - it succeeds even with validation errors.
            // We call validate() to catch semantic issues like:
            // - Missing interface field implementations
            // - Union members that aren't object types
            // - Invalid type references
            //
            // IMPORTANT: We still return the schema even if validation fails, because
            // we need it for document validation. A schema without a Query type or with
            // minor issues should still allow fragment and operation validation.
            match schema.validate() {
                Ok(valid_schema) => {
                    tracing::debug!(
                        type_count = valid_schema.types.len(),
                        "Successfully merged and validated schema"
                    );
                    MergedSchemaResult {
                        schema: Some(Arc::new(valid_schema.into_inner())),
                        diagnostics_by_file: Arc::new(HashMap::new()),
                    }
                }
                Err(with_errors) => {
                    tracing::warn!(
                        error_count = with_errors.errors.len(),
                        "Schema validation errors found (schema still usable for document validation)"
                    );
                    for apollo_diag in with_errors.errors.iter() {
                        tracing::debug!(error = %apollo_diag.error, "Schema validation error");
                    }
                    let diagnostics_by_file =
                        collect_apollo_diagnostics(&with_errors.errors, &embedded);
                    MergedSchemaResult {
                        schema: Some(Arc::new(with_errors.partial)),
                        diagnostics_by_file: Arc::new(diagnostics_by_file),
                    }
                }
            }
        }
        Err(with_errors) => {
            tracing::warn!(
                error_count = with_errors.errors.len(),
                "Schema build errors found (schema still usable for document validation)"
            );
            for apollo_diag in with_errors.errors.iter() {
                tracing::debug!(error = %apollo_diag.error, "Schema build error");
            }
            let diagnostics_by_file = collect_apollo_diagnostics(&with_errors.errors, &embedded);
            MergedSchemaResult {
                schema: Some(Arc::new(with_errors.partial)),
                diagnostics_by_file: Arc::new(diagnostics_by_file),
            }
        }
    }
}

/// Get merged schema diagnostics for a specific file.
///
/// Returns only the validation errors that originate from the specified file.
/// This is an O(1) lookup into the cached diagnostics `HashMap`.
pub fn merged_schema_diagnostics_for_file(
    db: &dyn GraphQLAnalysisDatabase,
    project_files: graphql_base_db::ProjectFiles,
    file_uri: &str,
) -> Vec<Diagnostic> {
    let result = merged_schema_with_diagnostics(db, project_files);
    result
        .diagnostics_by_file
        .get(file_uri)
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merged_schema_result_default_values() {
        let result = MergedSchemaResult {
            schema: None,
            diagnostics_by_file: Arc::new(HashMap::new()),
        };
        assert!(result.schema.is_none());
        assert!(result.diagnostics_by_file.is_empty());
    }

    #[test]
    fn test_merged_schema_result_with_schema() {
        let schema = apollo_compiler::Schema::builder()
            .parse("type Query { hello: String }", "schema.graphql")
            .build()
            .unwrap();

        let result = MergedSchemaResult {
            schema: Some(Arc::new(schema)),
            diagnostics_by_file: Arc::new(HashMap::new()),
        };
        assert!(result.schema.is_some());
        assert!(result.diagnostics_by_file.is_empty());
    }

    #[test]
    fn test_merged_schema_result_with_diagnostics() {
        let mut diagnostics = HashMap::new();
        diagnostics.insert(
            Arc::from("file:///schema.graphql"),
            vec![Diagnostic {
                severity: Severity::Error,
                message: Arc::from("Test error"),
                range: DiagnosticRange::default(),
                source: "test".into(),
                code: None,
                message_id: None,
                fix: None,
                suggestions: Vec::new(),
                help: None,
                url: None,
                tags: Vec::new(),
            }],
        );

        let result = MergedSchemaResult {
            schema: None,
            diagnostics_by_file: Arc::new(diagnostics),
        };
        assert!(result.schema.is_none());
        assert_eq!(result.diagnostics_by_file.len(), 1);
    }

    #[test]
    fn test_merged_schema_result_equality() {
        let result1 = MergedSchemaResult {
            schema: None,
            diagnostics_by_file: Arc::new(HashMap::new()),
        };
        let result2 = MergedSchemaResult {
            schema: None,
            diagnostics_by_file: Arc::new(HashMap::new()),
        };
        assert_eq!(result1, result2);
    }

    #[test]
    fn test_diagnostic_range_default() {
        let range = DiagnosticRange::default();
        assert_eq!(range.start.line, 0);
        assert_eq!(range.start.character, 0);
        assert_eq!(range.end.line, 0);
        assert_eq!(range.end.character, 0);
    }

    #[test]
    fn test_position_values() {
        let pos = Position {
            line: 10,
            character: 5,
        };
        assert_eq!(pos.line, 10);
        assert_eq!(pos.character, 5);
    }
}
