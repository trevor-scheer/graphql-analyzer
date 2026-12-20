# GraphQL Analyzer - Test Workspace

This is the test workspace for the GraphQL Analyzer project. It contains sample GraphQL projects used for testing the LSP server, CLI, and IDE features.

## Project Structure

The [root configuration](../.graphqlrc.yaml) defines these sample projects.

| Project                    | Purpose                                     |
| -------------------------- | ------------------------------------------- |
| `pokemon/`                 | Basic schema + operations with Apollo       |
| `starwars/`                | Basic schema + operations with Apollo       |
| `github/`                  | Multi-file schema with TS documents         |
| `countries/`               | Remote schema via introspection             |
| `apollo-app/`              | Client schema extensions                    |
| `relay-app/`               | Relay-style project                         |
| `lint-examples/`           | Per-rule lint demonstrations                |
| `resolved-schema/`         | Generated schema for validation             |
| `lint-ignores/`            | Inline lint ignore comment demos            |
| `schema-extensions/`       | Schema with extension files                 |
| `misconfigured-schema/`    | Intentionally broken config (missing files) |
| `misconfigured-documents/` | Intentionally broken config (missing files) |

Keep the intentionally misconfigured projects broken. They exercise missing-file diagnostics.

## Usage

Run commands from the repository root so the server and CLI can find the shared configuration.

```bash
cargo build --package graphql-lsp
cargo run --package graphql-cli -- validate --project pokemon
```

For editor tests, open the repository root, point your LSP client at
`target/debug/graphql-lsp`, and open a sample document in `test-workspace/`.
