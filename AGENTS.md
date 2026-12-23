# GraphQL Analyzer

GraphQL Analyzer provides a language server, CLI, and MCP server built on a shared
Rust analysis engine. Support both standalone GraphQL files and embedded documents.
Preserve real-time diagnostics, project-wide fragment resolution, and TypeScript
and JavaScript support when optimizing performance.

## Where to start

Read the relevant README and any nested `AGENTS.md` files along the path you're
editing. Check the current branch and diff before changing files. Use language
server navigation for definitions, references, and types when available.

| Area                                                 | Location                                                                                 |
| ---------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| Rust architecture, Salsa cache invariants, and tests | [crates/AGENTS.md](crates/AGENTS.md)                                                     |
| Validation and diagnostics                           | [crates/analysis](crates/analysis/AGENTS.md)                                             |
| Lint rules                                           | [crates/linter](crates/linter/AGENTS.md)                                                 |
| LSP dispatch and threading                           | [crates/lsp](crates/lsp/AGENTS.md)                                                       |
| Local configuration and remote schemas               | [crates/config](crates/config/AGENTS.md) and `crates/introspect/`                        |
| Node bindings and platforms                          | `crates/napi/` and `packages/core/`                                                      |
| ESLint and Oxlint integrations                       | `packages/eslint-plugin/` and `packages/oxlint-plugin/`                                  |
| VS Code extension                                    | [editors/vscode](editors/vscode/AGENTS.md)                                               |
| Sample projects                                      | [test-workspace](test-workspace/AGENTS.md) and the root [configuration](.graphqlrc.yaml) |

## Common tasks

Use the matching repository skill before starting a task. If your client doesn't
discover skills automatically, read the linked instructions directly.

| Task                             | Skill                                                          |
| -------------------------------- | -------------------------------------------------------------- |
| Reproduce and fix a bug          | [bug-fix-workflow](.agents/skills/bug-fix-workflow/SKILL.md)   |
| Add a lint rule                  | [adding-lint-rules](.agents/skills/adding-lint-rules/SKILL.md) |
| Implement an IDE feature         | [add-ide-feature](.agents/skills/add-ide-feature/SKILL.md)     |
| Troubleshoot the language server | [debug-lsp](.agents/skills/debug-lsp/SKILL.md)                 |
| Write tests                      | [testing-patterns](.agents/skills/testing-patterns/SKILL.md)   |
| Verify analysis performance      | [verify-perf](.agents/skills/verify-perf/SKILL.md)             |
| Review test organization         | [audit-tests](.agents/skills/audit-tests/SKILL.md)             |
| Open a pull request              | [create-pr](.agents/skills/create-pr/SKILL.md)                 |
| Review a pull request            | [review-pr](.agents/skills/review-pr/SKILL.md)                 |

When changing a lint rule, update its demonstration in `test-workspace/lint-examples/`.
Use `schema/` for schema rules and `src/` for operations and documents. Name the
file after the rule and include a violation. Keep the `lint-examples` project in
the root `.graphqlrc.yaml` explicit about every rule and its options. Remove both
the example and the configuration entry when deleting a rule.

## Development

- Keep changes focused on the request. Ask when requirements are unclear.
- Use `snake_case` for Rust functions and `UpperCamelCase` for types. Minimize
  visibility and keep implementations near their type definitions.
- Explain non-obvious decisions in comments. Avoid emoji in code and commits.
- Add tests for new behavior and regressions. Format Rust edits with `cargo fmt`.
- See [DEVELOPMENT.md](DEVELOPMENT.md) for setup, builds, and debugging.

| Check                       | Command                                                                                       |
| --------------------------- | --------------------------------------------------------------------------------------------- |
| Rust compile and build      | `cargo check`, `cargo build --workspace`                                                      |
| Rust formatting and linting | `cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`   |
| Rust tests                  | `cargo nextest run --workspace`, `cargo test --workspace --doc`                               |
| JavaScript and TypeScript   | `pnpm install --frozen-lockfile`, `pnpm run lint`, `pnpm run typecheck`, `pnpm run test:unit` |
| Repository formatting       | `pnpm run fmt:check`                                                                          |

## Pull requests

- Run relevant checks and review `git diff origin/main...HEAD` before opening a PR.
  Never bypass Git hooks or force-push to `main` or `master`.
- For user-facing changes to a [released component](RELEASES.md), run
  `knope document-change`. Include the PR link at the end of the first description
  line. Internal refactors, CI, documentation, and test-only changes don't need a changeset.
- Pass `--repo trevor-scheer/graphql-analyzer` to `gh` commands that accept it.
- Follow the [PR template](.github/PULL_REQUEST_TEMPLATE.md). Describe how a
  reviewer can verify the change manually and omit CI status.
