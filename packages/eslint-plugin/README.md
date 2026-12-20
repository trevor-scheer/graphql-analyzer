# @graphql-analyzer/eslint-plugin

ESLint plugin for GraphQL, powered by [graphql-analyzer]. A drop-in replacement
for [`@graphql-eslint/eslint-plugin`][graphql-eslint] — same plugin name, same
rule names, same flat-config preset names. The Rust analyzer does the work via
a native addon, so performance matches the CLI.

## Install

```sh
npm install --save-dev @graphql-analyzer/eslint-plugin
```

The plugin requires Node.js 18 or later and ESLint flat config.
Supported ESLint versions are `^8.40.0 || ^9.0.0 || ^10.0.0`.

For ESLint 10, use plugin version 0.1.5 or later and check
[ESLint 10’s Node.js requirements](https://eslint.org/docs/latest/use/migrate-to-10.0.0#drop-old-node).

npm automatically installs the native addon for your platform.

## Usage

```js
// eslint.config.mjs
import graphql from "@graphql-analyzer/eslint-plugin";

export default [
  {
    files: ["**/*.graphql"],
    languageOptions: { parser: graphql.parser },
    plugins: { "@graphql-analyzer": graphql },
    rules: graphql.configs["flat/operations-recommended"].rules,
  },
];
```

For embedded GraphQL in TypeScript/JavaScript files, the migration guide, the
full rule reference, and configuration via `.graphqlrc.yaml`, see the docs:

→ <https://trevor-scheer.github.io/graphql-analyzer/linting/eslint-plugin/>

## License

MIT OR Apache-2.0

[graphql-analyzer]: https://github.com/trevor-scheer/graphql-analyzer
[graphql-eslint]: https://the-guild.dev/graphql/eslint/docs
