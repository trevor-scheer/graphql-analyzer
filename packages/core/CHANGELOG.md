# Changelog

All notable changes to `@graphql-analyzer/core` (the Rust analyzer callable
from Node.js) will be documented in this file.
## 0.1.5 (2026-12-23)

### Fixes

- Handle escaped backticks in GraphQL templates and preserve the original file positions for diagnostics and edits. ([#1165](https://github.com/trevor-scheer/graphql-analyzer/pull/1165))
- Check description style on type extension members and report embedded schema diagnostics at their locations in JavaScript and TypeScript. ([#1166](https://github.com/trevor-scheer/graphql-analyzer/pull/1166))
- Honor scoped GraphQL ESLint suppression comments with trailing explanations, including comments after descriptions in embedded schemas. ([#1167](https://github.com/trevor-scheer/graphql-analyzer/pull/1167))
- Fix false positives in `require-selections` when an interface selection includes inline fragments. Report missing nested fields at the local fragment spread and keep suggested edits in the fragment's own file. ([#1164](https://github.com/trevor-scheer/graphql-analyzer/pull/1164))
- Report validation errors in ESLint presets, check embedded hosts against their project, and allow separate severity and client exclusions for `known-directives` in Oxlint. ([#1168](https://github.com/trevor-scheer/graphql-analyzer/pull/1168))
- Reuse native lint configuration across calls with the same rule options ([#1175](https://github.com/trevor-scheer/graphql-analyzer/pull/1175))
- Reuse parsed GraphQL schemas when merging standalone files ([#1178](https://github.com/trevor-scheer/graphql-analyzer/pull/1178))
- Skip unused schema mismatch checks when initializing native plugins ([#1177](https://github.com/trevor-scheer/graphql-analyzer/pull/1177))

## 0.1.4 (2026-12-20)

### Features

- Add `GraphqlProject` to validate and lint configured JavaScript and TypeScript files with an isolated project per working directory. ([#1155](https://github.com/trevor-scheer/graphql-analyzer/pull/1155))

### Fixes

- Extract static JavaScript and TypeScript literals marked with `/* GraphQL */`, including standalone templates. The default marker now ignores case. ([#1153](https://github.com/trevor-scheer/graphql-analyzer/pull/1153))
- Point inline GraphQL diagnostics, fixes and suggestions at the correct host columns and avoid duplicate validation errors for fragments in sibling templates. ([#1154](https://github.com/trevor-scheer/graphql-analyzer/pull/1154))

## 0.1.3 (2026-05-04)

### Features

#### Restructure `extensions.graphql-analyzer.extractConfig` to mirror [`@graphql-tools/graphql-tag-pluck`](https://the-guild.dev/graphql/tools/docs/graphql-tag-pluck), so users coming from `@graphql-eslint` (or any pluck-based pipeline) can paste their pluck config directly. Also accepts a `pluckConfig` alias for the same block.

**Field migration (breaking):**

| Old key                  | New key                          | Notes                                                                                     |
| ------------------------ | -------------------------------- | ----------------------------------------------------------------------------------------- |
| `magicComment`           | `gqlMagicComment`                | Default changed: `"GraphQL"` → `"graphql"` (pluck convention).                            |
| `tagIdentifiers`         | _(removed)_                      | Pluck has no equivalent — bare-tag names live in `globalGqlIdentifierName`; module-bound names are derived from imports. |
| `allowGlobalIdentifiers` | _(removed)_                      | Replaced by `globalGqlIdentifierName`. `false` and `[]` both disable bare extraction.    |
| `modules: string[]`      | `modules: Array<string \| { name, identifier? }>` | Per-module `identifier` constrains which export from the module is recognized as the GraphQL tag. Strings remain accepted as shorthand for `{ name }`. |

**Behavioral changes (breaking):**

- The default `gqlMagicComment` is now `"graphql"` (lowercase) instead of `"GraphQL"`. Comments like `/* GraphQL */ \`...\`` no longer trigger extraction unless `gqlMagicComment` is explicitly set back.
- The default modules list now matches pluck's, **excluding the legacy unscoped `apollo-*` packages** (`apollo-server*`, `apollo-boost`, `apollo-angular`). Modern Apollo lives at `@apollo/client(/core)`; users on a legacy stack should add the relevant module to `modules` explicitly.
- Named imports from a module without an `identifier` constraint (e.g. `graphql-tag`) are no longer tracked — they fall through to `globalGqlIdentifierName` (matches pluck). The default global list (`["gql", "graphql"]`) covers the common case; a renamed import like `import { gql as customGql } from "graphql-tag"` only works if `customGql` is added to `globalGqlIdentifierName`.
- Setting both `extractConfig` and `pluckConfig` on the same project is now a configuration error.

**New options:**

- `gqlVueBlock` — Vue SFC block name for raw GraphQL in custom `<graphql>` blocks.
- `skipIndent` — strip common leading whitespace from extracted GraphQL.

**Pluck migration example:**

```yaml
## Paste your pluck config under `pluckConfig` (or `extractConfig` — same shape)
extensions:
  graphql-analyzer:
    pluckConfig:
      modules:
        - graphql-tag
        - { name: "@apollo/client", identifier: gql }
      globalGqlIdentifierName: ["gql", "graphql"]
```

## 0.1.2 (2026-05-01)

### Fixes

- Fix `validate`, the LSP server, and the napi-based ESLint integration failing to resolve fragments defined in `.ts`/`.js` document files when the `gql` tag has no matching `import { gql } from ...` declaration. All three loading paths now default `extractConfig.allowGlobalIdentifiers` to `true` for files that the user has explicitly listed via `documents:`. Set `extensions.graphql-analyzer.extractConfig.allowGlobalIdentifiers: false` to opt back into the strict behavior. The napi loader additionally now reads `extractConfig` from the modern `extensions.graphql-analyzer.extractConfig` namespace (it was previously looking at the legacy `extensions.extractConfig`). ([#1035](https://github.com/trevor-scheer/graphql-analyzer/issues/1035))

## 0.1.1 (2026-04-27)

### Features

- `@graphql-analyzer/eslint-plugin` is now a true drop-in replacement for `@graphql-eslint/eslint-plugin`. ESLint `rules: { rule: [severity, options] }` payloads now reach the analyzer; embedded GraphQL in JS/TS hosts is extracted by the processor with positions remapped back to the host file; multi-project `.graphqlrc.yaml` configs route per-file via `getProjectForFile`; all five upstream flat presets ship with byte-for-byte content; the 30 GraphQL spec validation rule names are exposed as no-op stubs so existing configs load cleanly. `naming-convention` and `alphabetize` gain schema-side enforcement and the bulk of upstream's options. ([#1025](https://github.com/trevor-scheer/graphql-analyzer/pull/1025))

### Fixes

- Graduate all packages from the `-alpha` prerelease line to stable. The previous `0.X.Y-alpha.0` GitHub releases captured the actual feature/fix content (browser playground, ESLint plugin parity, etc.); this release just drops the prerelease suffix so the next published versions are normal SemVer ([#1027](https://github.com/trevor-scheer/graphql-analyzer/pull/1027)).

## 0.1.1-alpha.0 (2026-04-26)

### Features

#### Initial release of `@graphql-analyzer/eslint-plugin` and the `@graphql-analyzer/core` native addon. ([#1002](https://github.com/trevor-scheer/graphql-analyzer/pull/1002))

- Drop-in replacement for `@graphql-eslint/eslint-plugin` — same plugin names, rule names, and flat-config preset names (`flat/schema-recommended`, `flat/operations-recommended`).
- Native performance via the Rust analyzer through a napi-rs binding.
- Configuration via `.graphqlrc.yaml` under `extensions.graphql-analyzer.lint`, with auto-discovery from the linted file's directory.
- Embedded GraphQL extraction from TypeScript, JavaScript, Vue, Svelte, and Astro.
- ESLint 8.40+ and ESLint 9.x supported (flat config only).

#### `@graphql-analyzer/eslint-plugin`: every shared lint rule is now verified end-to-end against `@graphql-eslint/eslint-plugin` with identical diagnostic counts, messages, and source positions. Behavior changes that align ours to graphql-eslint:

- **Message format** (backticks → double quotes around identifiers): `require-import-fragment`, `require-nullable-fields-with-oneof`, `strict-id-in-types`, `selection-set-depth`, `no-deprecated`, `require-deprecation-date`, and several rules touched by the alphabetize/option-schema work.
- **Diagnostic position**: `no-scalar-result-type-on-mutation`, `relay-connection-types`, `require-deprecation-reason`, and `require-deprecation-date` now point at the relevant type/directive name node (matching graphql-eslint) rather than the field name. `unique-enum-value-names` points at each duplicate value's name token. `require-selections` points at the SelectionSet `{`.
- **Firing condition**: `naming-convention` no longer applies hardcoded `OperationDefinition: PascalCase`/`FragmentDefinition: PascalCase`/`Variable: camelCase` defaults — the rule now no-ops without explicit kind config, matching graphql-eslint.
- **Option schemas**: `alphabetize`, `no-root-type`, `match-document-filename`, `selection-set-depth`, and `require-description` now accept the same option shapes graphql-eslint does (`maxDepth` instead of `max_depth`, kind-filter objects, etc.).
- **Semantics**: `require-deprecation-date` now reads the `@deprecated(deletionDate: "DD/MM/YYYY")` argument (rather than scanning the `reason` substring) and emits the same `MESSAGE_INVALID_FORMAT` / `MESSAGE_INVALID_DATE` / `MESSAGE_CAN_BE_REMOVED` diagnostics graphql-eslint does.
- **Multi-config support**: the napi host now resets per `init()` call, so monorepos with multiple `.graphqlrc.yaml` projects no longer leak schema/document state from one project into another.

#### **Drop-in name parity** with `@graphql-eslint/eslint-plugin`: the three remaining mismatched rule names were renamed so all 31 shared rules now line up 1:1.

- `unused-fields` → `no-unused-fields` (config key: `unusedFields` → `noUnusedFields`)
- `unused-fragments` → `no-unused-fragments` (config key: `unusedFragments` → `noUnusedFragments`)
- `unused-variables` → `no-unused-variables` (config key: `unusedVariables` → `noUnusedVariables`)

This is a breaking change for users who configured these rules under their old names; update `.graphqlrc.yaml` lint config keys accordingly. Migration guide added at `linting/migrating-from-graphql-eslint`.

The ESLint shim now propagates `messageId` and `fix` from the analyzer through to `LintMessage`. The parity test compares `(line, column, endLine, endColumn, message, messageId, fix)` together per diagnostic so any drift across rules surfaces as a clean diff. graphql-eslint emits stable `messageId` values for ~22 shared rules; those are now matched verbatim — both kebab-case ids that mirror the rule name (e.g. `"no-anonymous-operations"`, `"alphabetize"`) and the SHOUTY_SNAKE constants graphql-eslint uses for richer per-site distinctions (e.g. `"HASHTAG_COMMENT"`, `"MISSING_ARGUMENTS"`, `"MESSAGE_REQUIRE_DATE"`, `"MUST_HAVE_CONNECTION_SUFFIX"`).

Behavioral parity tightened on the three newly-aligned rules:

- **`no-unused-fields`** message now reads `Field "X" is unused` (matching graphql-eslint), with the diagnostic still anchored at the field name token.
- **`no-unused-fragments`** message reads `Fragment "X" is never used.` and the diagnostic anchors on the `fragment` keyword token (graphql-js's NoUnusedFragmentsRule range, post graphql-eslint adapter).
- **`no-unused-variables`** message reads `Variable "$name" is never used in operation "Op".` (or `… is never used.` for anonymous ops) and anchors on the `$` sigil — matching graphql-js verbatim.

The `alphabetize` rule now emits a `LintMessage.fix` matching graphql-eslint's swap edit. Other rules that ship internal autofixes (`require-selections`, `no-unused-fragments`, `no-unused-variables`) continue to expose those fixes to LSP/CLI consumers but suppress them in the ESLint shim, since graphql-eslint either ships them as `suggest` or doesn't autofix them at all.

### Fixes

- Extend `description-style` and `require-description` to cover nested AST nodes (fields, arguments, input values, enum values, directives) and — for `require-description` — operation definitions, matching `@graphql-eslint/eslint-plugin` (closes part of [#1004](https://github.com/trevor-scheer/graphql-analyzer/issues/1004)) ([#1011](https://github.com/trevor-scheer/graphql-analyzer/pull/1011)).
- `require-nullable-result-in-root` now matches `@graphql-eslint/eslint-plugin` exactly: non-null list types like `[User!]!` are no longer flagged (only non-null *named* returns are), and the diagnostic message is `Unexpected non-null result <type> in type "<root>"` to match graphql-eslint's wording.
- `require-selections`: append `` or add to used fragment(s) `X` `` suffix when the missing field is reachable through fragments that don't contain it (closes part of [#1004](https://github.com/trevor-scheer/graphql-analyzer/issues/1004))
- Type-position diagnostics for `require-field-of-type-query-in-mutation-result` and `require-nullable-result-in-root` now report at the field's return type name node, matching `@graphql-eslint/eslint-plugin` (closes part of [#1004](https://github.com/trevor-scheer/graphql-analyzer/issues/1004)) ([#1008](https://github.com/trevor-scheer/graphql-analyzer/pull/1008)).
