---
name: verify-perf
description: Profile GraphQL Analyzer and verify Rust performance changes against saved release builds. Use for ESLint operation or schema linting, CLI project checks, and incremental editor diagnostics.
---

# Verify GraphQL Analyzer performance

## Launch

Pick a [workload](features/README.md) and a target before editing. Run from the repo root with Node, pnpm and Rust. Keep the verifier and fixture identical on both sides. For older revisions, apply the verifier commit to the baseline first.

```sh
mkdir -p target/perf
git rev-parse HEAD > target/perf/base.rev
pnpm install --frozen-lockfile
```

Build only the artifact you need. Run the same commands after one change with `next` in place of `base`. Keep both binaries until you finish profiling.

```sh
# ESLint
pnpm --filter @graphql-analyzer/eslint-plugin... run build
cp packages/core/graphql-analyzer.*.node target/perf/base.node

# CLI
cargo build --release -p graphql-cli
cp target/release/graphql target/perf/base-cli

# Editor
cargo build --release -p graphql-lsp-benches --bin editor_diagnostics
cp target/release/editor_diagnostics target/perf/base-editor
```

## Doctor

Check `git status --short`, `rustc -V`, `node -v`, and `uptime`. Run the chosen command with the same baseline on both sides. Confirm the expected diagnostics and identical binary hashes. Compare a small project with the target size. If the verifier cannot distinguish them, investigate before tuning.

## Drive

```sh
compare=.agents/skills/verify-perf/scripts/compare.mjs
node "$compare" operations target/perf/base.node target/perf/next.node > target/perf/operations.json
node "$compare" schema target/perf/base.node target/perf/next.node > target/perf/schema.json
node "$compare" cli target/perf/base-cli target/perf/next-cli > target/perf/cli.json
node "$compare" editor target/perf/base-editor target/perf/next-editor 1000 1000 > target/perf/editor.json
```

The optional final arguments are record types, query files and sample pairs. Defaults are 1000, 20 and 7. The runner discards a warmup pair and alternates order. Each sample starts a fresh process. Run one comparison at a time, away from builds. Use at least seven pairs for a verdict. One pair checks setup only.

Profile separately. Follow [the plugin profiling instructions](../../../DEVELOPMENT.md#profiling-native-initialization-and-linting) or use a CPU profiler on the CLI or editor binary. Repeat on the candidate. Check whether time moved out of the suspected function. Run the affected tests on both builds.

## Evidence

Keep the JSON, build revisions, patches, test logs and profiles in separate files under `target/perf/`. A failed command invalidates its output. Compare the diagnostic contents, workload counts, medians, ranges and number of faster pairs. Negative `changePct` means lower latency. If the difference is within baseline noise or pairs disagree, repeat with more pairs before calling a win. Record each hypothesis and keep or revert it before the next attempt.

## Cleanup

The runner removes its temporary project on exit. Keep the reports and any binaries needed to read native profiles. No server stays running.
