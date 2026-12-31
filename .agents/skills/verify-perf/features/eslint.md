# Lint GraphQL files in ESLint

Measure a fresh ESLint run with the recommended preset and the local native addon.

## Sub-features

- `operations` looks up deprecated fields in the project schema.
- `schema` checks the schema for a missing deprecation reason.

## How to get to it (user POV)

Run ESLint on query files with `flat/operations-recommended` or a schema with `flat/schema-recommended`.

## Driving it with compare.mjs

Build both addons and use the [comparison commands](../SKILL.md#drive). The ESLint worker checks the file list and expected rule in every file. The runner compares messages, locations, suggestions and fixes across builds.

- `operations` must report `no-deprecated` for every lookup.
- `schema` must report `require-deprecation-reason` once.
- For embedded queries run `pnpm bench:eslint --embedded --sizes 1000 --runs 7` at each revision. Both ESLint and Oxlint must report one violation per file.

## Gotchas

The runner swaps only the Rust addon. Keep `NAPI_RS_NATIVE_LIBRARY_PATH` unset outside the ESLint worker. Oxlint also reads it and would load the wrong addon. For JavaScript changes run [the full benchmark](../../../../DEVELOPMENT.md#benchmarking) at each revision instead. The primary metric covers `lintFiles`. Each sample also records `wallMs` including imports. Embedded mode times the whole CLI.
