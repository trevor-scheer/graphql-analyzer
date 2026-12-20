# Crates

Architecture, key concepts, and invariants for the Rust crate workspace.

---

## Crate Dependency Graph

```
graphql-lsp / graphql-cli / graphql-mcp    (entrypoints)
    ↓
graphql-ide          (Editor API, POD types)
    ↓
graphql-analysis     (Validation + Linting)
    ↓
graphql-hir          (Semantic layer, structure/body separation)
    ↓
graphql-syntax       (Parsing, TS/JS extraction)
    ↓
graphql-base-db      (Salsa database, FileId, memoization)
```

### Crate Purposes

| Crate        | Purpose                                    |
| ------------ | ------------------------------------------ |
| `base-db`    | Salsa database foundation, FileId          |
| `syntax`     | GraphQL parser, TS/JS extraction           |
| `hir`        | Semantic layer, structure/body separation  |
| `analysis`   | Validation and diagnostics                 |
| `ide-db`     | IDE-specific database queries              |
| `ide`        | IDE features (hover, completion, goto-def) |
| `linter`     | Lint rules and configuration               |
| `lsp`        | Language Server Protocol implementation    |
| `lsp-wasm`   | WebAssembly bindings for the LSP           |
| `napi`       | Node.js bindings for GraphQL Analyzer      |
| `cli`        | Command-line interface                     |
| `mcp`        | Model Context Protocol server              |
| `config`     | Project configuration (.graphqlrc.yaml)    |
| `introspect` | Remote schema introspection via HTTP       |
| `extract`    | GraphQL extraction from TS/JS files        |
| `apollo-ext` | Apollo-specific extensions                 |
| `types`      | Shared type definitions                    |
| `test-utils` | Testing utilities and fixtures             |

---

## Protected Core Features

Preserve these features when optimizing performance.

| Feature                       | Why Critical                      | What Enables It                                        |
| ----------------------------- | --------------------------------- | ------------------------------------------------------ |
| **Embedded GraphQL in TS/JS** | Most users write queries in TS/JS | `documentSelector` includes TS/JS in VS Code extension |
| **Real-time diagnostics**     | Users expect immediate feedback   | LSP `textDocument/didChange` notifications             |
| **Project-wide fragments**    | Fragments span many files         | `all_fragments()` indexes entire project               |

Consider filtering, lazy evaluation, debouncing, or configuration options.

---

## Salsa queries

Keep structure (names and types) separate from bodies (selection sets and directives).
Preserve these cache invariants when designing queries.

- Body-only edits leave structure queries cached.
- Editing one file leaves unrelated queries for other files cached.
- Global name indexes stay cached when names do not change.
- Body queries run only when their results are needed.

Use `#[salsa::input]` for external data such as file contents and configuration.
Use fine-grained `#[salsa::tracked]` queries for memoized results. Return a `FileId`
only when the query depends on that file.

## Snapshot safety

**`Analysis` snapshots and `AnalysisHost` must never share a non-Salsa lock.**
Salsa setters wait for outstanding snapshots to drop. If the setter holds a lock
that a snapshot needs, both threads can deadlock.

Store shared state in a Salsa input or tracked query. The `DbFiles` adapter reads
URI-to-`FileId` mappings from `FilePathMap` and file contents and metadata from
`FileEntryMap`. See [LSP threading and dispatch](lsp/AGENTS.md) for how workers use snapshots.

## GraphQL documents

Fragment scope spans the entire project. Operation names must be unique across the
project, as must fragment names. Resolve fragment spreads across files, follow
transitive dependencies, handle cycles, and validate every fragment against the schema.

If a fragment is missing, check that `project_files.document_file_ids(db)` includes
the file, that `graphql_hir::all_fragments` includes the fragment, and that its name is unique.

## Rust tests

Use the `testing-patterns` skill when writing tests and the `audit-tests` skill to review them.

- Keep unit tests in a `#[cfg(test)]` module beside the implementation.
- Put integration tests under `crates/<name>/tests/`.
- Use `graphql_test_utils::TestDatabase` for integration tests that query Salsa. Use a local test database for unit tests in crates that define database traits.
- Name tests for the scenario, such as `test_fragment_spread_on_union_type`, and cover both success and error cases.
