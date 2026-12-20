---
name: add-ide-feature
description: Add new IDE/LSP features like hover, goto definition, find references, or completion. Use when implementing editor features, LSP handlers, or IDE functionality.
---

# Adding IDE Features

Follow this workflow when implementing new LSP/IDE features.

## Architecture Overview

```
User Action → LSP Handler → graphql-ide → graphql-analysis → graphql-hir → graphql-syntax
                  ↓
            Response to Editor
```

## Step-by-Step Process

### 1. Understand the LSP Method

First, check the LSP specification for the method you're implementing:

| Feature          | LSP Method                    | Response Type                  |
| ---------------- | ----------------------------- | ------------------------------ |
| Hover            | `textDocument/hover`          | `Hover`                        |
| Goto Definition  | `textDocument/definition`     | `Location` or `LocationLink[]` |
| Find References  | `textDocument/references`     | `Location[]`                   |
| Completion       | `textDocument/completion`     | `CompletionItem[]`             |
| Document Symbols | `textDocument/documentSymbol` | `DocumentSymbol[]`             |

### 2. Define the POD Type

Add your result type in `crates/ide/src/types.rs`:

```rust
// Use plain-old-data types - no Salsa dependencies
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YourFeatureResult {
    pub location: Location,
    pub info: String,
}
```

### 3. Implement the Query

Add the feature method on `Analysis` in `crates/ide/src/analysis.rs`. Follow
`Analysis::hover` for a read-only query that delegates to a feature module.

```rust
impl Analysis {
    pub fn your_feature(
        &self,
        file: &FilePath,
        position: Position,
    ) -> Option<YourFeatureResult> {
        let registry = DbFiles::new(&self.db, self.project_files);
        your_feature::your_feature(&self.db, registry, self.project_files, file, position)
    }
}
```

### 4. Add Tests

Use the `AnalysisHost` setup in `crates/ide/src/lib.rs`. Add files with
`host.add_file`, call `host.rebuild_project_files()`, then query a fresh
`host.snapshot()`. Cover both standalone and embedded GraphQL, following
`test_hover_on_valid_file` and `test_hover_field_in_typescript_file`.

### 5. Wire Up the LSP Handler

Follow `crates/lsp/AGENTS.md` for dispatch and snapshot handling. For read-only
requests targeting one file, use a synchronous handler like `handle_hover` in
`crates/lsp/src/handlers/display.rs`.

```rust
pub(crate) fn handle_hover(snap: GlobalStateSnapshot, params: HoverParams) -> Option<Hover> {
    let position = convert_lsp_position(params.text_document_position_params.position);
    snap.analysis
        .hover(&snap.file_path, position)
        .map(convert_ide_hover)
}
```

### 6. Register in Server

Register the request in `handle_request` in `crates/lsp/src/main_loop.rs` using
`on_pool` for the read-only handler above. Advertise the capability in
`build_server_capabilities` in `crates/lsp/src/lib.rs`.

## Checklist

- [ ] LSP spec reviewed for method
- [ ] POD type defined in graphql-ide
- [ ] Query implemented on Analysis
- [ ] Tests written and passing
- [ ] LSP handler wired up
- [ ] Server capabilities updated
- [ ] Works in both .graphql and embedded GraphQL
