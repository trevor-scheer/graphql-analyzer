const scope = process.env.BENCH_PLUGIN;
const { default: module } =
  scope === "@graphql-analyzer"
    ? await import("../dist/index.js")
    : await import("@graphql-eslint/eslint-plugin");
const plugin = module.default ?? module;

export default [
  { files: ["**/*.js"], processor: plugin.processor },
  {
    files: ["**/*.graphql"],
    languageOptions: { parser: plugin.parser },
    plugins: { [scope]: plugin },
    rules: plugin.configs["flat/operations-recommended"].rules,
  },
];
