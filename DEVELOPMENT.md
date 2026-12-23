# Development Guide

This guide covers building, testing, and contributing to GraphQL Analyzer.

## Prerequisites

- Rust toolchain (see `rust-toolchain.toml` for version)
- Node.js and pnpm (for VS Code extension; versions pinned via `mise` — run `mise install`)
- Cargo (included with Rust)

## Building from Source

### Build Everything

```bash
cargo build --workspace
```

### Build Specific Components

```bash
# CLI
cargo build --package graphql-cli

# LSP server
cargo build --package graphql-lsp

# Release builds
cargo build --workspace --release
```

### Install CLI from Source

```bash
cargo install --git https://github.com/trevor-scheer/graphql-analyzer graphql-cli
```

## Testing

This project uses [cargo-nextest](https://nexte.st/) for running tests. It runs
test binaries in parallel and provides better output than `cargo test`.

```bash
# Install nextest
cargo install cargo-nextest

# Run all tests
cargo nextest run --workspace

# Run tests for a specific crate
cargo nextest run --package graphql-linter

# Run a specific test by name
cargo nextest run --workspace test_name

# Run with output (stdout visible)
cargo nextest run --workspace --no-capture
```

> **Note:** nextest doesn't support doctests. Run `cargo test --workspace --doc`
> separately if needed.

## Linting and Formatting

```bash
# Format code
cargo fmt

# Lint with Clippy
cargo clippy --workspace
```

## pnpm workspaces

The repo is a single pnpm workspace root. All JavaScript/TypeScript packages
are workspaces referenced from the root `package.json`:

| Workspace                    | Contents                                      |
| ---------------------------- | --------------------------------------------- |
| `editors/vscode`             | VS Code extension                             |
| `packages/core`              | `@graphql-analyzer/core` dispatcher (napi-rs) |
| `packages/core/npm/<triple>` | Per-platform native addon stubs (5 packages)  |
| `packages/eslint-plugin`     | `@graphql-analyzer/eslint-plugin`             |
| `test-workspace/<project>`   | Fixture projects for LSP/CLI tests            |

One `pnpm install` at the repo root wires everything together — workspace deps
resolve via symlinks rather than going through the registry.

### Root scripts

| Script                 | Runs                                                   |
| ---------------------- | ------------------------------------------------------ |
| `pnpm run build`       | `build` in every workspace that defines it             |
| `pnpm run build:debug` | `build:debug` in every workspace that defines it       |
| `pnpm run compile`     | `compile` in every workspace that defines it (VS Code) |
| `pnpm run watch`       | `watch` in every workspace that defines it (VS Code)   |
| `pnpm run typecheck`   | `tsc -b` across the TypeScript project graph           |
| `pnpm run lint`        | `oxlint .`                                             |
| `pnpm run package`     | Package the VS Code extension                          |
| `pnpm run test:unit`   | `test:unit` in every workspace that defines it         |
| `pnpm run test:e2e`    | `test:e2e` in every workspace that defines it          |
| `pnpm run fmt`         | `oxfmt --write .`                                      |
| `pnpm run fmt:check`   | `oxfmt --check .` (CI-friendly; no writes)             |

## VS Code Extension Development

### Setup

```bash
cd editors/vscode
pnpm install
pnpm run compile
```

### Development Mode

1. Open `editors/vscode` in VS Code
2. Press `F5` to launch the Extension Development Host
3. The extension automatically uses `target/debug/graphql-lsp` when running from the repo

### Commands

```bash
pnpm run compile      # Build extension
pnpm run watch        # Watch mode
pnpm run format       # Format TypeScript
pnpm run lint         # Lint TypeScript
pnpm run package      # Create .vsix file
```

### Testing Extension Builds

To test a platform-specific extension build from a PR, comment `/build-extension` on the PR. This will:

- Build LSP binaries for all platforms
- Package platform-specific VSIXs
- Post a comment with download links

## ESLint Plugin Development

The ESLint plugin (`@graphql-analyzer/eslint-plugin`) is a thin TypeScript
layer on top of `@graphql-analyzer/core`, which is the Rust analyzer compiled
to a native Node addon via napi-rs.

### One-time setup

```bash
# Build the native addon (debug — fast rebuilds; use `build` for release)
pnpm --filter @graphql-analyzer/core run build:debug

# Build the ESLint plugin TS sources
pnpm --filter @graphql-analyzer/eslint-plugin run build
```

The debug build produces `packages/core/graphql-analyzer.<triple>.node`; the
platform stubs under `packages/core/npm/<triple>/` pick up the `.node` file
from there.

### Testing changes end-to-end

The `test-workspace/eslint-migration` project is a demo workspace configured
to run both `@graphql-eslint/eslint-plugin` and `@graphql-analyzer/eslint-plugin`
against the same fixtures for comparison.

```bash
# Run graphql-analyzer plugin
pnpm --filter eslint-migration run lint:after

# Run graphql-eslint for comparison
pnpm --filter eslint-migration run lint:before
```

### Watch mode

```bash
# napi-rs doesn't have a watch mode; install cargo-watch (`cargo install cargo-watch`)
# if you want auto-rebuild on Rust source changes.
cargo watch -p graphql-analyzer-napi -s 'pnpm --filter @graphql-analyzer/core run build:debug'

# Plugin TS watch
pnpm --filter @graphql-analyzer/eslint-plugin run dev
```

## Web Playground

The `packages/web-ide` package hosts a Monaco-based browser playground wired to a wasm build of the language server. Useful for demos, prototyping, and validating cross-target behavior without spinning up VS Code.

### Prerequisites

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
```

### Build and run

```bash
cargo xtask web --dev    # opens http://localhost:5173 with hot reload
cargo xtask web          # static build under packages/web-ide/dist/
```

`xtask web` runs `wasm-pack build` for `crates/lsp-wasm` and then either `pnpm run dev` (when `--dev`) or `pnpm run build` against `packages/web-ide`. Vite serves the worker, the wasm bundle, and Monaco from a single dev server.

### End-to-end tests

The playground has a small Playwright suite at `packages/web-ide/tests/web-ide.spec.ts`:

```bash
cd packages/web-ide
pnpm exec playwright install chromium
pnpm run test:e2e
```

The tests run against the same Vite dev server as `xtask web --dev`.

## Benchmarking

### ESLint and Oxlint plugins

Run these commands from the repository root with Node, pnpm and Rust installed.

```bash
pnpm install --frozen-lockfile
pnpm bench:eslint
pnpm bench:eslint --embedded

# Quick check or custom comparison
pnpm bench:eslint --sizes 10,100 --operations 5 --runs 1
pnpm --silent bench:eslint --sizes 50,500,5000 --runs 7 --json > results.json
```

The command builds the local native addon in release mode and the TypeScript
plugin before measuring. The [runner](packages/eslint-plugin/bench/run.mjs)
generates temporary projects with **10, 100 and 1,000** record types plus
`Query` by default. Each type has six fields including a link to another
record. The runner measures two workloads separately.

- **Schema** lints a single SDL file with `flat/schema-recommended`.
- **Operations** lints 20 query files against that schema with
  `flat/operations-recommended`. The file count and query shape stay fixed
  across sizes. Each query selects a deprecated field and a nested record.

Both plugins use the same ESLint 9 build (upstream still uses APIs removed
in ESLint 10), files and GraphQL config. Each sample runs in a fresh Node
process with `NODE_ENV=production` and ESLint's result cache off. The runner
discards one round per workload and size to warm the filesystem, rotates
which plugin runs first, then reports medians of five runs per plugin.
The analyzer also enables its own `validation` rule for compiler errors
without a named rule. The runner checks that all shared preset settings
match and that each generated file produces exactly one diagnostic
(`require-deprecation-reason` on the schema and `no-deprecated` on each query).

| Metric    | What it measures                                                                      |
| --------- | ------------------------------------------------------------------------------------- |
| `wallMs`  | Elapsed time from importing ESLint and the plugin through completion of `lintFiles`   |
| `lintMs`  | Time spent in `lintFiles` alone, including project loading                            |
| `cpuMs`   | Process user and system CPU time over the `wallMs` interval, including native threads |
| `peakMiB` | Peak resident memory of the whole process, including Node and native allocations      |

Oxlint skips standalone GraphQL files. Use `--embedded` to compare all three
plugins on the same queries embedded in JavaScript `gql` templates. Both
ESLint plugins use their own processors and recommended presets. Oxlint
uses the corresponding lint rules with the same options and its single
`validation` rule for spec checks. Each CLI must report exactly one
`no-deprecated` error per file.

In this mode `wallMs` covers the entire CLI invocation, including Node
startup and JSON formatting. CPU and peak RSS cover the CLI process.
Compare within each mode since the CLI timings include more work than the
ESLint API timings. Only the API mode reports `lintMs`.

Use `--json` for raw samples, medians, the Git revision and environment
details. Compare on the same idle machine. These synthetic projects measure
a fresh lint run with the recommended presets. The analyzer handles
some spec rules internally, so matching settings and diagnostics do not
imply identical internal checks. Results don't measure incremental editor
updates or the cost of reporting hundreds of diagnostics in a single file.

#### Profiling a lint run

Use `--profile <directory>` to run each plugin once and write an interactive
HTML flame graph and a raw Node `.cpuprofile` per workload. Use separate
directories to keep before and after profiles. Run timings separately since
sampling affects performance.

```bash
pnpm bench:eslint --sizes 1000 --profile target/profiles/standalone
pnpm bench:eslint --embedded --sizes 1000 --profile target/profiles/embedded

# Time or profile a local, self-contained SDL file
pnpm bench:eslint --schema path/to/schema.graphql
pnpm bench:eslint --schema path/to/schema.graphql --profile target/profiles/local
```

`--schema` copies only the SDL file into a temporary project and runs the
recommended schema rules. Check diagnostic counts before comparing times.
Unlike generated fixtures, real schemas can yield different counts. For
example, a large number of fixes can make range conversion expensive.

Open an HTML file locally. Frame width shows the share of samples in the
function and its callees. Hover for details or click to zoom. The table
ranks functions by samples spent in the function itself. Node profiles the
main JavaScript thread. Time in the Rust addon can appear under the calling
JavaScript function, and native worker threads are outside this view.
Profiles can include local file paths.

#### Profiling native initialization and linting

On Linux, install gperftools (`libprofiler.so.0` and `google-pprof`) and
binutils. On Ubuntu these are in `google-perftools` and `binutils`. Use the
local release build with its symbol table intact. No kernel perf access is
needed.

```bash
pnpm bench:eslint --native-profile target/native --sizes 1000
pnpm bench:eslint --native-profile target/native --schema path/to/schema.graphql
pnpm bench:eslint --native-profile target/native --embedded --sizes 1000
```

The runner preloads the CPU sampler only in the lint process. It profiles
our ESLint plugin and, for embedded queries, our Oxlint plugin. Open the
`-native.html` graph and click `init_from_config` or `lint_file` to zoom.
Widths count samples under those Rust host calls. The graph excludes Node
startup, calls outside those stacks and work on other threads without
either frame. Very short phases can be missed. Try a larger schema if
there are too few samples.

Keep the `.folded` stacks for other flamegraph tools. The raw `.prof` file
requires the same Node and addon binaries for symbolization. Use separate
output directories for each revision. Measure timings without profiling.

### Rust

```bash
# Run all benchmarks
cargo bench

# Run specific benchmark
cargo bench parse_cold

# Save baseline for comparison
cargo bench -- --save-baseline main

# Compare against baseline
cargo bench -- --baseline main
```

## Debugging

### LSP Server

```bash
# Run with debug logging
RUST_LOG=debug target/debug/graphql-lsp

# Module-specific logging
RUST_LOG=graphql_lsp=debug,graphql_analysis=info target/debug/graphql-lsp
```

### OpenTelemetry Tracing

graphql-analyzer supports [OpenTelemetry](https://opentelemetry.io/) tracing
for diagnosing performance issues. Traces provide detailed timing data for LSP
operations like file changes, validation, and schema loading.

#### VS Code

1. Start a collector (see [Running Jaeger](#running-jaeger) below)
2. Enable OTEL in VS Code settings:
   - Set `graphql-analyzer.debug.otelEnabled` to `true`
   - Optionally adjust `graphql-analyzer.debug.otelEndpoint` (default: `http://localhost:4317`)
3. Restart the language server (Command Palette: "graphql-analyzer: Restart Language Server")
4. Use the "graphql-analyzer: Test OpenTelemetry Connection" command to verify connectivity
5. Open [http://localhost:16686](http://localhost:16686) to view traces

#### VS Code Tracing Settings

| Setting              | Type    | Default                 | Description                                                                    |
| -------------------- | ------- | ----------------------- | ------------------------------------------------------------------------------ |
| `debug.logLevel`     | string  | `warn`                  | Server log verbosity. Higher levels may impact performance on large codebases. |
| `debug.otelEnabled`  | boolean | `false`                 | Export traces via OpenTelemetry to an OTLP collector.                          |
| `debug.otelEndpoint` | string  | `http://localhost:4317` | OTLP collector gRPC endpoint.                                                  |

All settings are under the `graphql-analyzer` namespace.

#### CLI

```bash
# Run with tracing enabled
OTEL_TRACES_ENABLED=1 target/debug/graphql-lsp

# Custom endpoint
OTEL_TRACES_ENABLED=1 \
  OTEL_EXPORTER_OTLP_ENDPOINT=http://my-collector:4317 \
  target/debug/graphql-lsp

# Combine with log level control
RUST_LOG=info OTEL_TRACES_ENABLED=1 target/debug/graphql-lsp
```

#### Running Jaeger

[Jaeger](https://www.jaegertracing.io/) is an open-source tracing backend that
works out of the box with graphql-analyzer's OTLP export.

**Docker:**

```bash
docker run -d --name jaeger \
  -p 4317:4317 \
  -p 16686:16686 \
  jaegertracing/all-in-one:latest
```

**Podman:**

```bash
podman run -d --name jaeger \
  -p 4317:4317 \
  -p 16686:16686 \
  docker.io/jaegertracing/all-in-one:latest
```

**Docker Compose:**

```yaml
services:
  jaeger:
    image: jaegertracing/all-in-one:latest
    ports:
      - "4317:4317" # OTLP gRPC
      - "16686:16686" # Jaeger UI
```

| Port  | Purpose                                                 |
| ----- | ------------------------------------------------------- |
| 4317  | OTLP gRPC ingestion (what graphql-analyzer connects to) |
| 16686 | Jaeger UI for viewing traces                            |

To stop Jaeger: `docker stop jaeger && docker rm jaeger` (or `podman`).

#### Log Levels and Performance

The default log level is `warn`, which has negligible overhead even on large
codebases (10k+ files). Setting the level to `info` or `debug` activates text
log formatting for all instrumented functions, which can noticeably impact
performance during initial load and file changes.

For performance investigation, use OTEL tracing (which batches and exports
asynchronously) rather than increasing the log level. To debug a specific
module without global overhead:

```bash
RUST_LOG=warn,graphql_lsp::server=debug target/debug/graphql-lsp
```

#### Interpreting Traces

In Jaeger UI, look for the `graphql-analyzer` service. Key spans:

- **`did_change`** -- Triggered on every edit. Shows time in change application and re-validation.
- **`did_save`** -- Triggered on file save. Includes cross-file diagnostics.
- **`validate_file_with_snapshot`** -- Core validation path (parsing, HIR, analysis).
- **`load_workspace_config`** -- Initial project loading (config, file discovery, introspection).

#### Troubleshooting

- **No traces appearing:** Run "graphql-analyzer: Test OpenTelemetry Connection" to verify the collector is reachable. Check the "graphql-analyzer Debug" output channel for OTEL messages. Ensure the server was restarted after enabling OTEL.
- **Collector not reachable:** Verify the container is running (`docker ps`). Check port 4317 is free.
- **High overhead:** Check if `debug.logLevel` is `info` or `debug` -- text log formatting is typically the bottleneck, not OTEL.

## Project Structure

```
graphql-analyzer/
├── crates/
│   ├── analysis/     # Validation layer (Salsa queries)
│   ├── base-db/      # Salsa database foundation
│   ├── cli/          # CLI tool
│   ├── config/       # .graphqlrc parser
│   ├── extract/      # Extract GraphQL from TS/JS
│   ├── hir/          # High-level IR (semantic layer)
│   ├── ide/          # IDE features API
│   ├── ide-db/       # IDE database extensions
│   ├── introspect/   # Remote schema introspection
│   ├── linter/       # Lint rules engine
│   ├── lsp/          # LSP server
│   ├── mcp/          # MCP server
│   ├── napi/         # napi-rs native addon bindings
│   └── syntax/       # Parsing layer
├── editors/
│   └── vscode/       # VS Code extension
├── packages/
│   ├── core/         # @graphql-analyzer/core (dispatcher + platform stubs)
│   └── eslint-plugin/# @graphql-analyzer/eslint-plugin
├── benches/          # Performance benchmarks
└── tests/            # Integration tests
```

## Architecture

The codebase uses a query-based, incremental architecture inspired by [rust-analyzer](https://rust-analyzer.github.io/book/contributing/architecture.html):

```
graphql-lsp / graphql-cli / graphql-mcp
    ↓
graphql-ide (Editor API)
    ↓
graphql-analysis (Validation + Linting)
    ↓
graphql-hir (Semantic layer)
    ↓
graphql-syntax (Parsing)
    ↓
graphql-db (Salsa database)
```

Key technologies:

- **Salsa** - Incremental computation framework
- **lsp-server** + **crossbeam-channel** + **threadpool** - sync LSP main loop and worker pool (rust-analyzer-style)
- **apollo-compiler** - GraphQL parsing and validation

## Creating Releases

Releases are automated via CI using [Knope](https://knope.tech) with changesets.

### Create a Changeset

```bash
# Interactive mode
knope document-change

# Or create manually in .changeset/
```

Changeset format:

```markdown
---
graphql-analyzer-lsp: minor
---

Add support for feature X
```

Target one or more knope package names:

| Change                                 | Target                           |
| -------------------------------------- | -------------------------------- |
| CLI feature or bug fix                 | `graphql-analyzer-cli`           |
| LSP or VS Code extension change        | `graphql-analyzer-lsp` (coupled) |
| MCP server change                      | `graphql-analyzer-mcp`           |
| Native addon (Rust or any npm package) | `graphql-analyzer-core`          |
| ESLint plugin (JS-only change)         | `graphql-analyzer-eslint-plugin` |

See [`RELEASES.md`](./RELEASES.md) for the full release pipeline.

### Release Flow

1. Create changesets for your changes
2. Merge to main
3. CI creates a Release PR
4. Merge the Release PR
5. CI builds and publishes releases

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run `cargo fmt` and `cargo clippy`
5. Run `cargo test`
6. Open a pull request

For VS Code extension changes, also run:

```bash
cd editors/vscode
pnpm run format:check
pnpm run lint
```
