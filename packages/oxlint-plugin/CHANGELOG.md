# Changelog

All notable changes to `@graphql-analyzer/oxlint-plugin` will be documented in this file.
## 0.1.1 (2026-12-23)

### Fixes

- Handle escaped backticks in GraphQL templates and preserve the original file positions for diagnostics and edits. ([#1165](https://github.com/trevor-scheer/graphql-analyzer/pull/1165))
- Check description style on type extension members and report embedded schema diagnostics at their locations in JavaScript and TypeScript. ([#1166](https://github.com/trevor-scheer/graphql-analyzer/pull/1166))
- Honor scoped GraphQL ESLint suppression comments with trailing explanations, including comments after descriptions in embedded schemas. ([#1167](https://github.com/trevor-scheer/graphql-analyzer/pull/1167))
- Fix false positives in `require-selections` when an interface selection includes inline fragments. Report missing nested fields at the local fragment spread and keep suggested edits in the fragment's own file. ([#1164](https://github.com/trevor-scheer/graphql-analyzer/pull/1164))
- Report validation errors in ESLint presets, check embedded hosts against their project, and allow separate severity and client exclusions for `known-directives` in Oxlint. ([#1168](https://github.com/trevor-scheer/graphql-analyzer/pull/1168))
- Reuse native lint configuration across calls with the same rule options ([#1175](https://github.com/trevor-scheer/graphql-analyzer/pull/1175))
- Reuse parsed GraphQL schemas when merging standalone files ([#1178](https://github.com/trevor-scheer/graphql-analyzer/pull/1178))
- Skip unused schema mismatch checks when initializing native plugins ([#1177](https://github.com/trevor-scheer/graphql-analyzer/pull/1177))

## 0.1.0 (2026-12-20)

### Features

- Lint and validate GraphQL embedded in JavaScript and TypeScript with Oxlint, including schema-aware checks and cross-file fragments. ([#1155](https://github.com/trevor-scheer/graphql-analyzer/pull/1155))
