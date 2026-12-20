# Linter Crate

Guidance for working with the lint rules system.

---

## Adding Lint Rules

Use the `adding-lint-rules` skill.

- Give each rule its own module under `src/rules/`, a unique name, a default severity, and documentation.
- Use HIR queries for semantic information and the cached parse tree for syntax checks.
- Test both inputs that trigger the rule and valid inputs that should pass.

---

## Configuration

Lint config lives under the `graphql-analyzer` extension namespace in
`.graphqlrc.yaml`, and uses camelCase rule names.

```yaml
extensions:
  graphql-analyzer:
    lint: recommended
```

You can also configure individual rules.

```yaml
extensions:
  graphql-analyzer:
    lint:
      rules:
        noAnonymousOperations: error
        noDeprecated: warn
```

The loader ignores `extensions.lint`. The config validator emits a
`misnamespaced-extension` warning when the namespace is missing.
