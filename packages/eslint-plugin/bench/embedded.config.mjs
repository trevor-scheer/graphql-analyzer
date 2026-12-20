import { operationsRecommended } from "../dist/configs.js";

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
    rules: Object.fromEntries(
      Object.entries(operationsRecommended).map(([id, value]) => [
        id.replace("@graphql-analyzer", scope),
        value,
      ]),
    ),
  },
];
