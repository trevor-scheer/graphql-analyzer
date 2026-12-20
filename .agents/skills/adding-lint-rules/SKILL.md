---
name: adding-lint-rules
description: Add new GraphQL lint rules following project patterns. Use when implementing a lint rule, adding validation logic, or extending the linter with new checks.
---

# Adding Lint Rules

Follow this process when implementing a new lint rule for the GraphQL linter.

## Step 1: Choose the Rule Type

Select based on the context your rule needs:

| Rule Type                    | Use When                   | Context Available      |
| ---------------------------- | -------------------------- | ---------------------- |
| `StandaloneDocumentLintRule` | No schema needed           | Document and fragments |
| `DocumentSchemaLintRule`     | Schema validation needed   | Document + Schema      |
| `StandaloneSchemaLintRule`   | Schema checks              | Schema types           |
| `ProjectLintRule`            | Cross-file analysis needed | All project files      |

## Step 2: Create the Rule File

Create `crates/linter/src/rules/your_rule.rs`. Implement `LintRule` for the
rule's unique camelCase name, description, and default severity. Implement
`check` using the signature for the selected trait in `crates/linter/src/traits.rs`.
See `no_deprecated.rs` for a document rule that uses the schema.

## Step 3: Register the Rule

Add the rule to `crates/linter/src/rules/mod.rs`:

1. Add `mod your_rule;`
2. Add `pub use your_rule::YourRule;`
3. Register in the matching collection in `crates/linter/src/registry.rs`

## Step 4: Write Tests

Add tests in the same file or a dedicated test module. For example,
`test_deprecated_field_warning` and `test_no_warning_for_non_deprecated_fields`
in `no_deprecated.rs` share a schema and exercise different field selections.
Check the diagnostic message and location for the violation, and confirm
that valid input yields no diagnostics.

## Step 5: Update Documentation

Add your rule to `crates/linter/README.md` with:

- Rule name and description
- Example of violation
- Example of correct usage
- Configuration options (if any)

## Step 6: Test Incrementally

Run tests as you develop:

```bash
cargo test --package graphql-linter your_rule
cargo test --package graphql-linter
cargo clippy --package graphql-linter
```

## Checklist

Before considering the rule complete:

- [ ] Rule type matches context requirements
- [ ] Rule file created with proper trait implementation
- [ ] Rule exported in `mod.rs` and registered in `registry.rs`
- [ ] Tests cover violation detection
- [ ] Tests cover valid usage (no false positives)
- [ ] Edge cases tested (empty input, malformed input)
- [ ] Documentation updated in linter README
- [ ] Added a failing example under `test-workspace/lint-examples/` and enabled the rule in the root `.graphqlrc.yaml`
- [ ] `cargo test` passes
- [ ] `cargo clippy` is clean

## Performance Considerations

- Avoid expensive operations in hot paths
- Consider caching if rule needs repeated lookups
- For `ProjectLintRule`, be mindful of cross-file iteration cost
- Profile with `cargo bench` if rule is complex

## Reference

See existing rules in `crates/linter/src/rules/` for patterns:

- `no_deprecated.rs` - Simple field checking
- `require_selections.rs` - Selection set analysis
- `redundant_fields.rs` - Cross-reference checking
