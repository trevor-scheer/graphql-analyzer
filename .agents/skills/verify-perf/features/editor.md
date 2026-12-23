# Edit an operation

Measure how long the IDE takes to report and clear a field error as a developer types.

## Sub-features

- `editor-error` removes the last letter of `oldName` and checks for one `fields-on-correct-type` error.
- `editor-repair` restores the letter and checks that the error disappears.

## How to get to it (user POV)

Open `operations/lookup0.graphql` in a configured project. Delete and restore the last letter of `oldName` without saving.

## Driving it with compare.mjs

Build each revision with `cargo build --release -p graphql-lsp-benches --bin editor_diagnostics`. Copy `target/release/editor_diagnostics` to a separate path per revision.

```sh
node .agents/skills/verify-perf/scripts/compare.mjs editor target/perf/base-editor target/perf/next-editor 1000 1000 > target/perf/editor.json
```

Each sample warms both edits, then checks 500 delete and repair pairs. The report includes the mean milliseconds per edit for each sample. The verifier compares every error with the first one and includes that diagnostic once in the report.

## Gotchas

The benchmark uses the same `update_file_and_snapshot` and `diagnostics` calls as `didChange`. It excludes project loading, LSP transport, and scheduling. Keep the operation count fixed within a comparison. Use 20 queries as a small project control.
