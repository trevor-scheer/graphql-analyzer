---
graphql-analyzer-cli: patch
graphql-analyzer-lsp: patch
graphql-analyzer-mcp: patch
graphql-analyzer-core: patch
graphql-analyzer-eslint-plugin: patch
graphql-analyzer-oxlint-plugin: patch
---

Fix false positives in `require-selections` when an interface selection includes inline fragments. Report missing nested fields at the local fragment spread and keep suggested edits in the fragment's own file. ([#1164](https://github.com/trevor-scheer/graphql-analyzer/pull/1164))
