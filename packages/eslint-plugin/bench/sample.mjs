// One process per sample. Neither plugin's project caches survive between runs.
import assert from "node:assert/strict";
import { relative } from "node:path";

const [, , scope, workload, operationCount] = process.argv;
const schema = workload === "schema";
const cpuStart = process.cpuUsage();
const start = performance.now();
const { ESLint } = await import("eslint-v9");
const { default: module } =
  scope === "@graphql-analyzer"
    ? await import("../dist/index.js")
    : await import("@graphql-eslint/eslint-plugin");
const plugin = module.default ?? module;
const { rules } = plugin.configs[`flat/${workload}-recommended`];
const eslint = new ESLint({
  overrideConfigFile: true,
  overrideConfig: {
    files: ["**/*.graphql"],
    languageOptions: { parser: plugin.parser },
    plugins: { [scope]: plugin },
    rules,
  },
});

const lintStart = performance.now();
const results = await eslint.lintFiles([schema ? "schema.graphql" : "operations/*.graphql"]);
const end = performance.now();
const { user, system } = process.cpuUsage(cpuStart);
const { maxRSS } = process.resourceUsage();

// Each target has exactly one deliberate violation. In particular, no-deprecated
// can only fire if the operation was checked against the project schema.
const expected = schema
  ? ["schema.graphql"]
  : Array.from({ length: Number(operationCount) }, (_, i) => `operations/lookup${i}.graphql`);
const rule = schema ? "require-deprecation-reason" : "no-deprecated";
assert.deepEqual(
  results.map((r) => relative(process.cwd(), r.filePath).replaceAll("\\", "/")).sort(),
  expected.sort(),
);
for (const { filePath, messages } of results) {
  assert.deepEqual(
    messages.map((m) => m.ruleId),
    [`${scope}/${rule}`],
    `${scope} ${filePath}: ${JSON.stringify(messages.slice(0, 3))}`,
  );
}

console.log(
  JSON.stringify({
    rules: Object.fromEntries(
      Object.entries(rules).map(([key, value]) => [key.slice(scope.length + 1), value]),
    ),
    sample: {
      wallMs: end - start,
      lintMs: end - lintStart,
      cpuMs: (user + system) / 1000,
      peakMiB: maxRSS / 1024,
    },
  }),
);
