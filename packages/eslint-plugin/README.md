# @graphql-analyzer/eslint-plugin

Run native [graphql-analyzer] rules and JavaScript GraphQL custom rules in
ESLint. The default parser supports the [GraphQL-ESLint][graphql-eslint]
custom-rule API, including GraphQL visitors, `rawNode()`, `typeInfo()`, schema
services, and sibling operations.

Built-in rules use the Rust analyzer. Custom JavaScript rules run in ESLint.
Some built-in configuration and validation-rule differences still require
changes when migrating from GraphQL-ESLint.

## Install

Install the plugin and its GraphQL peer dependency:

```sh
npm install --save-dev @graphql-analyzer/eslint-plugin graphql@^16.5.0
```

The plugin requires Node.js 18+, ESLint flat config (8.40+, 9.x or 10.x)
and `graphql` version `^16.5.0`. For ESLint 10, use plugin version 0.1.5
or later and check [ESLint 10’s Node.js requirements](https://eslint.org/docs/latest/use/migrate-to-10.0.0#drop-old-node).

npm installs the native addon for your platform through optional dependencies.

## Use native rules

Set schema and documents in your GraphQL project configuration. You can also
set native rule defaults there:

```yaml
# .graphqlrc.yaml
schema: schema.graphql
documents: "src/**/*.graphql"
extensions:
  graphql-analyzer:
    lint:
      rules:
        noAnonymousOperations: error
```

Select the corresponding ESLint rules:

```js
// eslint.config.mjs
import graphql from "@graphql-analyzer/eslint-plugin";

export default [
  {
    files: ["**/*.graphql"],
    languageOptions: { parser: graphql.parser },
    plugins: { "@graphql-analyzer": graphql },
    rules: { "@graphql-analyzer/no-anonymous-operations": "error" },
  },
];
```

ESLint enables native rules and forwards explicit rule options to Rust. These
options take precedence over the corresponding `.graphqlrc.yaml` options.
The native engine routes files to the matching project in multi-project configs.

## Add custom rules

Register custom rules through ESLint's `plugins` configuration and keep
`graphql.parser`. Import `GraphQLESLintRule`, `requireGraphQLSchema`, and
`requireGraphQLOperations` from this package when writing typed or
schema-aware rules. Use ESLint's ordinary `RuleTester` with the same parser.

For embedded GraphQL, add `processor: graphql.processor` to your host-language
configuration. Keep that language's parser and rules. The processor exposes
virtual `.graphql` documents, so the GraphQL config above also applies to
embedded custom rules. Reports, suggestions, and safe fixes map back to the
original file.

Vue and Svelte extraction also need `typescript` 5 or 6 for their loader's
runtime API, plus the framework dependencies listed in the documentation.
TypeScript 7 alone does not satisfy that loader requirement.

## Choose native-only mode

Use `graphql.fastParser` for standalone GraphQL files when all rules are
native. Use `graphql.fastProcessor` for native embedded checks, with the
host-language parser. These entry points avoid loading the JavaScript
compatibility frontend. They do not provide GraphQL node visitors or parser
services to custom rules.

The compatible parser adds JavaScript parsing and ESLint traversal. Its cost
depends on the workload; ESLint performance is not equivalent to CLI performance.

See the [ESLint plugin documentation] for complete configuration, custom-rule
examples, supported embedded forms, and migration limitations.

## License

MIT OR Apache-2.0

[graphql-analyzer]: https://github.com/trevor-scheer/graphql-analyzer
[graphql-eslint]: https://the-guild.dev/graphql/eslint/docs
[ESLint plugin documentation]: https://trevor-scheer.github.io/graphql-analyzer/linting/eslint-plugin/
