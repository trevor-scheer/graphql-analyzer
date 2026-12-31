# Changelog

All notable changes to the GraphQL LSP will be documented in this file.

## 0.2.8 (2026-12-30)

### Fixes

- Handle isolated language server requests and exit cleanly on shutdown ([#1187](https://github.com/trevor-scheer/graphql-analyzer/pull/1187))
- Ignore custom language server paths and environment overrides in VS Code Restricted Mode ([GHSA-9vxm-xqff-6hfw](https://github.com/trevor-scheer/graphql-analyzer/security/advisories/GHSA-9vxm-xqff-6hfw))

## 0.2.7 (2026-12-23)

### Fixes

- Handle escaped backticks in GraphQL templates and preserve the original file positions for diagnostics and edits. ([#1165](https://github.com/trevor-scheer/graphql-analyzer/pull/1165))
- Check description style on type extension members and report embedded schema diagnostics at their locations in JavaScript and TypeScript. ([#1166](https://github.com/trevor-scheer/graphql-analyzer/pull/1166))
- Honor scoped GraphQL ESLint suppression comments with trailing explanations, including comments after descriptions in embedded schemas. ([#1167](https://github.com/trevor-scheer/graphql-analyzer/pull/1167))
- Fix false positives in `require-selections` when an interface selection includes inline fragments. Report missing nested fields at the local fragment spread and keep suggested edits in the fragment's own file. ([#1164](https://github.com/trevor-scheer/graphql-analyzer/pull/1164))
- Reuse parsed GraphQL schemas when merging standalone files ([#1178](https://github.com/trevor-scheer/graphql-analyzer/pull/1178))

## 0.2.6 (2026-12-20)

### Fixes

- Extract static JavaScript and TypeScript literals marked with `/* GraphQL */`, including standalone templates. The default marker now ignores case. ([#1153](https://github.com/trevor-scheer/graphql-analyzer/pull/1153))
- Point inline GraphQL diagnostics, fixes and suggestions at the correct host columns and avoid duplicate validation errors for fragments in sibling templates. ([#1154](https://github.com/trevor-scheer/graphql-analyzer/pull/1154))

## 0.2.5 (2026-05-04)

### Features

- Remove the `require-id-field` lint rule — strict subset of `require-selections` with cosmetic differences. Migrate `requireIdField: <severity>` to `requireSelections: [<severity>, { requireAllFields: true }]` (or pass the same `fields:` list as `fieldName:` if you customised it) ([#1083](https://github.com/trevor-scheer/graphql-analyzer/pull/1083))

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

### Fixes

- `require-selections`: emit one quick-fix suggestion per missing `idName` instead of a single autofix that stacks every candidate. Picking which `idName` to add is a semantic choice; the IDE menu now offers one entry per candidate, matching `@graphql-eslint`. The single-candidate case still autofixes ([#1079](https://github.com/trevor-scheer/graphql-analyzer/pull/1079))

## 0.2.4 (2026-05-01)

### Fixes

- Fix `validate`, the LSP server, and the napi-based ESLint integration failing to resolve fragments defined in `.ts`/`.js` document files when the `gql` tag has no matching `import { gql } from ...` declaration. All three loading paths now default `extractConfig.allowGlobalIdentifiers` to `true` for files that the user has explicitly listed via `documents:`. Set `extensions.graphql-analyzer.extractConfig.allowGlobalIdentifiers: false` to opt back into the strict behavior. The napi loader additionally now reads `extractConfig` from the modern `extensions.graphql-analyzer.extractConfig` namespace (it was previously looking at the legacy `extensions.extractConfig`). ([#1035](https://github.com/trevor-scheer/graphql-analyzer/issues/1035))

## 0.2.3 (2026-04-30)

### Features

- Add `resty-field-names` lint rule to detect REST anti-patterns ([#930](https://github.com/trevor-scheer/graphql-analyzer/pull/930))

### Fixes

- Rename diagnostic `source` values to short, semantic labels: parser/`apollo-compiler` errors are now reported as `syntax`/`validation`, and project-wide unused-field/-fragment warnings are reattributed from `graphql-analysis` to `graphql-linter` ([#1041](https://github.com/trevor-scheer/graphql-analyzer/pull/1041))

#### Port `@graphql-eslint`'s unit tests verbatim into Rust unit tests under `crates/linter/src/rules/upstream/`, expanding lint-rule parity coverage from the existing single-fixture-per-rule integration test to upstream's full per-rule edge-case set. Surfaced and fixed multiple rule parity bugs along the way.

- `alphabetize`: locale-aware comparison so lowercase sorts before uppercase when names are case-insensitively equal (matches JS `localeCompare` en-US behavior); inline-fragment sentinel in selection ordering — a named field that should sort before an inline fragment now fires unconditionally; `{` and `...` group buckets are recognized in the `groups` option for selection ordering; single-pass depth-first recursion changes the diagnostic emission order to match upstream; `InputValueDefinition` arguments are now labeled `"input value"` (was `"argument"`); operation-type labels (`query`/`mutation`/`subscription`/`schema definition`) are tracked in definitions ordering for anonymous-node handling.

- `description-style`: now emits `messageId: "description-style"` on diagnostics, required for correct ESLint shim consumption.

- `lone-executable-definition`: the `ignore` option is now implemented and accepted.

- `match-document-filename`: `UPPER_CASE` style is now recognized; the `prefix` option is now implemented; a plain string is now accepted as shorthand for a `DefinitionTypeConfig`; the extension check now fires on anonymous operations in addition to named ones.

- `naming-convention`: `gqlType.name.value` and `gqlType.gqlType.name.value` selector predicates are now supported; the `!=` predicate operator is now supported alongside `=`; ESLint `[{...}]` array-wrapped options are now unwrapped automatically; `forbiddenPatterns` regex values are now displayed in `/pattern/flags` format matching upstream.

- `no-deprecated`: bare `@deprecated` with no explicit `reason` argument now fires with the GraphQL spec default reason "No longer supported" (was silently skipped); input object field deprecation is now checked when an argument value is an object literal; non-string `@deprecated(reason: ...)` values (e.g. numeric literals) are now stringified at the HIR level so the rule no longer incorrectly fires on them.

- `no-duplicate-fields`: duplicate variable definitions and duplicate arguments within an operation are now also caught (previously only duplicate field selections were reported).

- `no-one-place-fragments`: fragment spread occurrence count is now the raw spread count across the document rather than the count of unique containing definition sites. A fragment spread twice within one operation counts as 2 uses.

- `no-unreachable-types`: unreachable directive definitions are now reported (built-in directives are always skipped); directive argument types are tracked for reachability — types referenced only by directive arguments with executable locations are considered reachable; a reverse-implementors pass means when an interface becomes reachable, all types implementing it become reachable too; unreachable scalars are now reported (were unconditionally excluded before); per-file diagnostics are sorted by source position; per-declaration error counts for type extensions via a new `schema_utils::raw_schema_type_defs()` helper.

- `no-unused-fields`: `ignoredFieldSelectors` option added — accepts `[parent.name.value=X][name.value=Y]` selectors (with `/regex/` support) to skip Relay pagination boilerplate fields; `skipRootTypes` option added — defaults to `true` to preserve existing behavior, set to `false` to check root type fields (required for full upstream parity).

- `no-unused-variables`: cross-file fragment variable usage is now tracked — a variable used inside a fragment defined in another file is no longer incorrectly reported as unused.

- `relay-arguments`: built-in scalars (`Int`, `Float`, `String`, `Boolean`, `ID`) are now recognized as valid types for `after`/`before` cursor arguments (previously only user-defined scalars were accepted).

- `relay-connection-types`: list-wrapped `pageInfo` (e.g. `pageInfo: [PageInfo]!`) is now rejected; per-declaration error counts for type extensions.

- `relay-edge-types`: non-Object edge types (scalar, union, enum, interface) now emit `MUST_BE_OBJECT_TYPE` instead of being silently skipped; `listTypeCanWrapOnlyEdgeType` now scans every Object and Interface type in the schema rather than only connection types.

- `relay-page-info`: per-declaration error counts for type extensions.

- `require-deprecation-date`: type-level `@deprecated` directives (e.g. `scalar Old @deprecated`) are now checked in addition to field, enum value, and argument directives.

- `require-deprecation-reason`: empty (`""`) and whitespace-only (`"  "`) `reason` strings are now treated as missing (mirrors upstream's `.trim()` check); type-level `@deprecated` directives are now checked in addition to field, enum value, and argument directives.

- `require-description`: per-kind type flags added (`ObjectTypeDefinition`, `InterfaceTypeDefinition`, `EnumTypeDefinition`, `ScalarTypeDefinition`, `InputObjectTypeDefinition`, `UnionTypeDefinition`) — each accepts a boolean that overrides the umbrella `types` flag when set; `rootField` option implemented to fire on undescribed fields of root operation types independently of `FieldDefinition`; `ignoredSelectors` option implemented using `[type=Kind][name.value=X]` attribute-selector syntax with `/regex/` support for the name value.

- `require-import-fragment`: default imports (`# import 'path'`) are now supported and validated against project files; path-based fragment-presence validation for named imports — the referenced file must actually contain the named fragment when the file is present in the project.

- `require-nullable-fields-with-oneof`: checking is now extended to output object types with `@oneOf` (previously only input types were checked). A non-null field on `type Foo @oneOf` now produces a diagnostic.

- `require-selections`: `fieldName` option introduced with OR semantics — any one of the listed field names satisfies the requirement per selection set; `requireAllFields: true` option added for AND semantics with one diagnostic per missing field; `fields` is kept as a deprecated alias for `fieldName`. **Breaking change**: the previous `fields: [...]` behavior required ALL listed fields simultaneously; that AND semantics is now only available via `requireAllFields: true`.

- `selection-set-depth`: cross-file fragment spreads are now inlined when computing depth, so a spread into a fragment defined in a sibling file contributes to the depth count correctly.

- All lint rules: `# eslint-disable-next-line <rule>`, `# eslint-disable <rule>`, and `# eslint-enable <rule>` directive comments in `.graphql` files are now honored across the full production lint pipeline (LSP, CLI, MCP). Previously these directives were parsed only in the upstream test harness and had no effect on real user output.

## 0.2.2 (2026-04-27)

### Fixes

- `@graphql-analyzer/eslint-plugin` is now a true drop-in replacement for `@graphql-eslint/eslint-plugin`. ESLint `rules: { rule: [severity, options] }` payloads now reach the analyzer; embedded GraphQL in JS/TS hosts is extracted by the processor with positions remapped back to the host file; multi-project `.graphqlrc.yaml` configs route per-file via `getProjectForFile`; all five upstream flat presets ship with byte-for-byte content; the 30 GraphQL spec validation rule names are exposed as no-op stubs so existing configs load cleanly. `naming-convention` and `alphabetize` gain schema-side enforcement and the bulk of upstream's options. ([#1025](https://github.com/trevor-scheer/graphql-analyzer/pull/1025))
- Graduate all packages from the `-alpha` prerelease line to stable. The previous `0.X.Y-alpha.0` GitHub releases captured the actual feature/fix content (browser playground, ESLint plugin parity, etc.); this release just drops the prerelease suffix so the next published versions are normal SemVer ([#1027](https://github.com/trevor-scheer/graphql-analyzer/pull/1027)).

## 0.2.3-alpha.0 (2026-04-26)

### Features

- Add browser playground (`@graphql-analyzer/web-ide`) backed by a wasm build of the language server. The LSP can now compile to `wasm32-unknown-unknown` via the new `graphql-lsp-wasm` crate.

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

## 0.2.1 (2026-04-19)

### Features

- Add help text, related locations, and documentation URLs to diagnostics ([#934](https://github.com/trevor-scheer/graphql-analyzer/pull/934))
- Add `matchDocumentFilename` lint rule that enforces operation and fragment names match their filename
- Add `relayArguments` lint rule to enforce Relay-compliant pagination arguments on connection fields ([#988](https://github.com/trevor-scheer/graphql-analyzer/pull/988))
- Add `relayConnectionTypes` lint rule ([#984](https://github.com/trevor-scheer/graphql-analyzer/pull/984))
- Add `relayEdgeTypes` lint rule to enforce Relay-compliant edge type definitions ([#992](https://github.com/trevor-scheer/graphql-analyzer/pull/992))
- Add `relayPageInfo` lint rule to enforce Relay PageInfo type specification ([#986](https://github.com/trevor-scheer/graphql-analyzer/pull/986))
- Add `requireDeprecationDate` lint rule
- Add `requireImportFragment` lint rule ([#991](https://github.com/trevor-scheer/graphql-analyzer/pull/991))
- Add `requireTypePatternWithOneof` lint rule enforcing that types with `@oneOf` contain both `ok` and `error` fields

### Fixes

- Add `noRootType` lint rule to disallow certain root type definitions in the schema
- Add `requireNullableFieldsWithOneof` lint rule ([#985](https://github.com/trevor-scheer/graphql-analyzer/pull/985))
- Add `requireNullableResultInRoot` lint rule ([#994](https://github.com/trevor-scheer/graphql-analyzer/pull/994))
- Validate that `resolvedSchema` paths point to existing files ([#982](https://github.com/trevor-scheer/graphql-analyzer/pull/982))

## 0.2.0 (2026-04-12)

### Breaking Changes

#### Namespace extensions under `extensions.graphql-analyzer` and add resolved schema support ([#966](https://github.com/trevor-scheer/graphql-analyzer/pull/966))

BREAKING: `client`, `lint`, and `extractConfig` must now be nested under `extensions.graphql-analyzer` in `.graphqlrc.yaml`.

New: `resolvedSchema` config option to validate queries against a build-generated schema while keeping source files for navigation.

### Features

- Add directive IDE features: go-to-definition, hover, find references, and document/workspace symbols ([#969](https://github.com/trevor-scheer/graphql-analyzer/pull/969))
- Show inlay type hints on non-leaf (object type) fields in queries ([#970](https://github.com/trevor-scheer/graphql-analyzer/pull/970))

## 0.1.16 (2026-04-10)

### Fixes

- Eliminate the `FileRegistry` parking_lot `RwLock` from `Analysis` snapshots, which removes a class of LSP deadlocks triggered by rapid schema file edits. The previous fixes (#779, #784, #949) all worked around the same root cause: snapshots reached back into the host through a side-channel `RwLock` whose writer-blocks-readers semantics created a lock-ordering cycle with Salsa's setter/snapshot protocol. URI ↔ FileId resolution now lives in Salsa as a `FilePathMap` input, so snapshots resolve paths through `&db` and never share a non-Salsa lock with the host.
- Fix LSP server panics during rapid schema edits. `LineIndex::line_col` previously asserted that the byte offset was in-bounds and on a char boundary, panicking the `spawn_blocking` worker when a Salsa-cached lint diagnostic span survived a content edit and was then converted against a freshly-built `LineIndex` for the new (shorter) source. The function now clamps stale offsets to the end of source and snaps mid-character offsets to the nearest preceding boundary, emitting a `tracing::warn!` so the upstream bug stays visible without crashing the server. Also makes the `Uri::from_str` call sites in the `code_action` and `code_lens` handlers fall back to skipping the request rather than panicking, and installs a global panic hook plus a `JoinError`-payload extractor so future panics surface their actual message and backtrace in the logs instead of the useless `task N panicked`.

## 0.1.15 (2026-04-07)

### Fixes

- Add tracing logs at every lock acquire/release point in `ProjectHost` and `AnalysisHost`, plus Salsa snapshot creation/clone/drop, to help diagnose deadlocks during rapid consecutive schema file edits.

## 0.1.14 (2026-04-04)

### Features

- Add `requireSelections` lint rule for cache normalization ([#944](https://github.com/trevor-scheer/graphql-analyzer/pull/944))

### Fixes

- Add "did you mean?" suggestions for config typos ([#932](https://github.com/trevor-scheer/graphql-analyzer/pull/932))
- Fix LSP deadlock during rapid schema edits in large codebases ([#949](https://github.com/trevor-scheer/graphql-analyzer/pull/949))

## 0.1.13 (2026-03-30)

### Features

- Add structured config validation for unmatched file patterns and unknown lint rules/presets ([#835](https://github.com/trevor-scheer/graphql-analyzer/pull/835))

### Fixes

- Fix unused fragment auto-fix in TS/JS files to delete the entire variable declaration instead of just the GraphQL content ([#487](https://github.com/trevor-scheer/graphql-analyzer/issues/487))

## 0.1.12 (2026-03-29)

### Features

- Rename lint rule names from snake_case to camelCase for consistency with config format ([#811](https://github.com/trevor-scheer/graphql-analyzer/pull/811))
- Add environment variable interpolation (`${VAR}` and `${VAR:default}`) in config files ([#788](https://github.com/trevor-scheer/graphql-analyzer/pull/788))
- Support JSON introspection result files as schema source ([#789](https://github.com/trevor-scheer/graphql-analyzer/pull/789))
- Support inline lint ignore comments for per-case suppression of lint rules
- Support package.json "graphql" key for config discovery ([#791](https://github.com/trevor-scheer/graphql-analyzer/pull/791))
- Add noDuplicateFields, noUnreachableTypes, requireDeprecationReason, noHashtagDescription, and uniqueEnumValueNames to the recommended lint preset
- Add TOML config format support (.graphqlrc.toml, graphql.config.toml) ([#792](https://github.com/trevor-scheer/graphql-analyzer/pull/792))
- Support URL-with-headers inline schema syntax from graphql-config standard ([#790](https://github.com/trevor-scheer/graphql-analyzer/pull/790))
- Add Vue, Svelte, and Astro framework support for GraphQL extraction ([#787](https://github.com/trevor-scheer/graphql-analyzer/pull/787))

### Fixes

- Add `alphabetize` lint rule to enforce alphabetical ordering of fields, arguments, and variables ([#614](https://github.com/trevor-scheer/graphql-analyzer/pull/614))
- Add `descriptionStyle` lint rule: Enforces consistent description style (block vs inline) (broken out from #613)
- Add `inputName` lint rule: Enforces that input type names end with a specific suffix (broken out from #613)
- Add `loneExecutableDefinition` lint rule: Requires each file to contain only one executable definition (operation or fragment) (broken out from #613)
- Add `namingConvention` lint rule: Enforces naming conventions for operations, fragments, and variables (broken out from #613)
- Add `noDuplicateFields` lint rule: Disallows duplicate fields within the same selection set (broken out from #613)
- Add `noHashtagDescription` lint rule: Disallows using # comments as type descriptions in schema (broken out from #613)
- Add `noOnePlaceFragments` lint rule: Detects fragments that are used in only one place and could be inlined (broken out from #613)
- Add `noScalarResultTypeOnMutation` lint rule: Disallows scalar return types on mutation fields (broken out from #613)
- Add `noTypenamePrefix` lint rule: Disallows field names that are prefixed with their parent type name (broken out from #613)
- Add `noUnreachableTypes` lint rule: Detects types that are not reachable from any root operation type (broken out from #613)
- Add `requireFieldOfTypeQueryInMutationResult` lint rule: Requires mutation result types to include a field of the Query type (broken out from #613)
- Add `requireDeprecationReason` and `requireDescription` lint rules (broken out from #613)
- Add schema lint rule execution infrastructure ([#812](https://github.com/trevor-scheer/graphql-analyzer/pull/812))
- Add `selectionSetDepth` lint rule: Limits the depth of selection set nesting to prevent overly complex queries (broken out from #613)
- Add `strictIdInTypes` lint rule: Requires object types to have an ID field (broken out from #613)
- Add `uniqueEnumValueNames` lint rule: Detects duplicate enum value names across different enum types (broken out from #613)

## 0.1.11 (2026-03-16)

### Fixes

- Fix deadlock when textDocument/didSave arrives immediately after textDocument/didChange ([#784](https://github.com/trevor-scheer/graphql-analyzer/pull/784))
- Fix missing semantic validation when schema has build errors (duplicate types, etc.) ([#783](https://github.com/trevor-scheer/graphql-analyzer/pull/783))

## 0.1.10 (2026-03-15)

### Fixes

- Move diagnostics computation in did_change to blocking thread to prevent async runtime starvation on large schema changes
- Fix panic on goto definition, find references, and code lens for fields from type extensions across files ([#778](https://github.com/trevor-scheer/graphql-analyzer/pull/778))

## 0.1.9 (2026-03-14)

### Fixes

- Use project extract config during document discovery instead of defaults ([#769](https://github.com/trevor-scheer/graphql-analyzer/pull/769))

## 0.1.8 (2026-03-14)

### Fixes

- Fix extension crash on activation due to duplicate `checkStatus` command registration. The status bar item now uses a dedicated `jumpToLogs` command to avoid conflicting with the LSP server's `checkStatus` command.

## 0.1.7 (2026-03-14)

### Features

- Add user-facing trace capture for performance debugging ([#761](https://github.com/trevor-scheer/graphql-analyzer/pull/761))

### Fixes

- Support schema types defined only via `extend type` across schema files ([#756](https://github.com/trevor-scheer/graphql-analyzer/pull/756))
- Fix hover showing 0 usages for fields on nested types ([#742](https://github.com/trevor-scheer/graphql-analyzer/pull/742))
- Fix SWC parse error on `.ts` files containing generic arrow functions ([#765](https://github.com/trevor-scheer/graphql-analyzer/pull/765))
- Add debug logging for schema merge error details ([#737](https://github.com/trevor-scheer/graphql-analyzer/pull/737))
- Only count and load files that contain GraphQL content during project initialization, reducing noise in the file count for projects with many TS/JS files. Remove the "maybe slow" warning popup for large file counts. Clicking the status bar item now opens the debug output channel. ([#759](https://github.com/trevor-scheer/graphql-analyzer/pull/759))
- Include file path in SWC parser error messages instead of "input" ([#736](https://github.com/trevor-scheer/graphql-analyzer/pull/736))

## 0.1.6 (2026-03-09)

### Features

- Add VSCode settings for OpenTelemetry tracing and reduce default log level to warn for better performance on large codebases. OTEL dependencies are now always included (no longer behind a cargo feature flag). ([#724](https://github.com/trevor-scheer/graphql-analyzer/pull/724))

### Fixes

- Add --version / -V flag to graphql-lsp binary ([#727](https://github.com/trevor-scheer/graphql-analyzer/pull/727))

## 0.1.5 (2026-03-06)

### Features

- Support request cancellation via spawn_blocking ([#712](https://github.com/trevor-scheer/graphql-analyzer/pull/712))
- Implement incremental text synchronization for improved editing performance ([#275](https://github.com/trevor-scheer/graphql-analyzer/pull/275))
- Support rename symbol for fragments, operations, and variables ([#717](https://github.com/trevor-scheer/graphql-analyzer/pull/717))
- Add schema keyword completions for type definition documents ([#696](https://github.com/trevor-scheer/graphql-analyzer/pull/696))
- Add signature help for field and directive arguments ([#716](https://github.com/trevor-scheer/graphql-analyzer/pull/716))

### Fixes

- Drop duplicate parse errors that appeared at incorrect positions ([#711](https://github.com/trevor-scheer/graphql-analyzer/pull/711))
- Fix false positive in redundant fields rule for fields with different sub-selections ([#719](https://github.com/trevor-scheer/graphql-analyzer/pull/719))
- Fix UTF-16 position handling for files with non-ASCII characters ([#710](https://github.com/trevor-scheer/graphql-analyzer/pull/710))

## 0.1.4 (2026-03-05)

### Fixes

- Pre-filter files for field usage analysis using schema coordinates index
- Optimize type name goto-definition with pre-computed index ([#702](https://github.com/trevor-scheer/graphql-analyzer/pull/702))
- Pre-filter files for type reference lookups with per-file index

## 0.1.3 (2026-03-02)

### Features

- Add type name completions in type positions ([#679](https://github.com/trevor-scheer/graphql-analyzer/pull/679))
- Add cross-file diagnostic refresh on save ([#672](https://github.com/trevor-scheer/graphql-analyzer/pull/672))
- Add directive completions and directive argument completions ([#675](https://github.com/trevor-scheer/graphql-analyzer/pull/675))
- Add enum value completions in argument positions ([#674](https://github.com/trevor-scheer/graphql-analyzer/pull/674))
- Add field argument completions ([#673](https://github.com/trevor-scheer/graphql-analyzer/pull/673))
- Add input object field completions ([#678](https://github.com/trevor-scheer/graphql-analyzer/pull/678))
- Add top-level keyword completions ([#677](https://github.com/trevor-scheer/graphql-analyzer/pull/677))

### Fixes

- Fix monolithic fragment/operation index cache invalidation in document validation ([#653](https://github.com/trevor-scheer/graphql-analyzer/pull/653))
- Use targeted field usage analysis for hover instead of whole-project analysis ([#645](https://github.com/trevor-scheer/graphql-analyzer/issues/645))
- Use per-file aggregation queries for incremental unused field/fragment detection ([#646](https://github.com/trevor-scheer/graphql-analyzer/issues/646))
- Use HIR source locations for O(1) goto-definition instead of linear schema scanning ([#656](https://github.com/trevor-scheer/graphql-analyzer/pull/656))
- Add pre-filtering to find-references using cached per-file queries ([#659](https://github.com/trevor-scheer/graphql-analyzer/pull/659))
- Add interface implementors index for O(1) completion lookups ([#654](https://github.com/trevor-scheer/graphql-analyzer/pull/654))
- Replace linear lookups with HashMap for O(1) access in symbols and field usage analysis ([#655](https://github.com/trevor-scheer/graphql-analyzer/pull/655))
- Log Salsa query cache hit/miss at debug level for performance diagnostics ([#668](https://github.com/trevor-scheer/graphql-analyzer/pull/668))

## 0.1.2 (2026-02-24)

### Features

- Add configurable client directive support for Apollo and Relay via extensions.client config option ([#626](https://github.com/trevor-scheer/graphql-analyzer/pull/626))

### Fixes

- Add @oneOf directive to schema builtins so it is recognized in all schemas without being explicitly defined ([#621](https://github.com/trevor-scheer/graphql-analyzer/pull/621))
- Fix spurious validation errors for projects with no schema ([#625](https://github.com/trevor-scheer/graphql-analyzer/pull/625))
- Full IDE support for schema type extensions: multi-location goto-def on type names shows both base type and extensions, correct document symbol labels, order-independent extension merging, directive tracking on all schema elements, and scalar type extension support ([#633](https://github.com/trevor-scheer/graphql-analyzer/pull/633))

#### Strict validation mode and pattern diagnostics ([#620](https://github.com/trevor-scheer/graphql-analyzer/pull/620))

**CLI Changes:**

- `validate` now fails by default if no schema files are found (exit code 2)
- Added `--syntax-only` flag to skip schema validation and only check document syntax
- Fails if no document files are found matching configured patterns

**LSP Changes:**

- Added per-pattern error diagnostics for both `schema` and `documents`: each pattern that matches no files shows an error on the specific pattern in the config
- Added summary error diagnostic on `schema`/`documents` key when ALL patterns fail to match
- Diagnostics now underline just the key name (not the colon)

## 0.1.1 (2026-02-12)

### Features

#### Support schema definitions in TypeScript/JavaScript files ([#561](https://github.com/trevor-scheer/graphql-analyzer/pull/561))

Schema files configured via `.graphqlrc.yaml` can now be TypeScript or JavaScript files containing GraphQL schema definitions in tagged template literals (e.g. `gql\`type User { ... }\``). Diagnostics, linting, and validation all report correct line/column positions within the original TS/JS file.

### Fixes

- Fix cargo audit vulnerabilities by updating dependencies (bytes, time, git2, vergen-git2, indicatif, rmcp) ([#563](https://github.com/trevor-scheer/graphql-analyzer/pull/563))

## 0.1.0 (2026-02-02)

### Features

- Initial release

## 0.1.0-alpha.13 (2026-02-02)

### Fixes

- Add standalone graphql-lsp and graphql-mcp binaries

## 0.1.0-alpha.12 (2026-02-02)

### Fixes

- Fix ARM64 Linux cross-compilation by switching from native-tls to rustls

## 0.1.0-alpha.11 (2026-02-01)

### Fixes

- Fix ARM64 Linux cross-compilation by installing OpenSSL in Docker container

## 0.1.0-alpha.10 (2026-02-01)

### Fixes

- Fix release workflow: add ARM64 Linux builds using cross, fix changeset consumption

## 0.1.0-alpha.9 (2026-02-01)

### Fixes

- Initial release with multi-package versioning

## 0.1.0-alpha.8 (2026-02-01)

### Fixes

- Initial release with multi-package versioning

## 0.1.0-alpha.7 (2026-02-01)

### Fixes

- Initial release with multi-package versioning
