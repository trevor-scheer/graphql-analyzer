# Check a GraphQL project

Measure how long a fresh CLI process takes to validate and lint a local project.

## Sub-features

- `validation` catches an unknown field in a probe query.
- `lint` reports the deprecated field in every generated lookup.

## How to get to it (user POV)

Run `graphql check --format json` in the project directory.

## Driving it with compare.mjs

Save each release build of `graphql` under a separate name.

- Run `node .agents/skills/verify-perf/scripts/compare.mjs cli target/perf/base-cli target/perf/next-cli > target/perf/cli.json`.
- Expect one validation error in the extra probe and one `noDeprecated` error per lookup. The CLI exits with code 1 for these deliberate violations.
- Compare wall time including process startup, project loading, checks, and JSON output. The runner parses the report after the timer stops.

## Gotchas

The CLI counts only files with issues in `stats.total_files`. The generated schema has no issues, so that count excludes it.
