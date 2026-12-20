# @graphql-analyzer/oxlint-plugin

Validate and lint GraphQL inside JavaScript and TypeScript with Oxlint's
[JS plugin API](https://oxc.rs/docs/guide/usage/linter/js-plugins). The package
uses the Rust analyzer through `@graphql-analyzer/core`. No ESLint installation
is required.

## Quick start

```sh
npm install --save-dev oxlint @graphql-analyzer/oxlint-plugin
```

Point the analyzer at your local schema and the files containing operations.

```yaml
# .graphqlrc.yml
schema: schema.graphql
documents: "src/**/*.{js,jsx,ts,tsx}"
```

Enable the checks in `.oxlintrc.json`.

```json
{
  "jsPlugins": ["@graphql-analyzer/oxlint-plugin"],
  "rules": {
    "graphql-analyzer/validation": "error",
    "graphql-analyzer/no-anonymous-operations": "error",
    "graphql-analyzer/no-duplicate-fields": "warn"
  }
}
```

Run `npx oxlint src` from the project root. Use the npm distribution of
Oxlint (tested with 1.96 and 1.98). The plugin discovers the GraphQL config
in the working directory or its parents and loads the project at startup.
Enable individual lint rules in Oxlint with kebab-case names. The
`validation` rule reports GraphQL syntax and schema validation errors.

## Scope

Use static tagged templates such as `` gql`query Greeting { hello }` ``
or prefix a template with `/* GraphQL */`. Configure custom tags through
`extensions.graphql-analyzer.extractConfig`.

This initial release targets command-line checks of JS/TS files. Oxlint
skips standalone `.graphql` and `.gql` files. Use `graphql check` for those
files. Autofixes and editor refresh are outside this release.
