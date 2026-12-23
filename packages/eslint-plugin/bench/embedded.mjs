import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { operationsRecommended } from "../dist/configs.js";
import oxlintPlugin from "../../oxlint-plugin/index.js";

const require = createRequire(import.meta.url);
const eslint = join(dirname(require.resolve("eslint-v9/package.json")), "bin/eslint.js");
const oxlint = join(dirname(require.resolve("oxlint/package.json")), "bin/oxlint");
const config = fileURLToPath(new URL("embedded.config.mjs", import.meta.url));
const usage = new URL("usage.mjs", import.meta.url).href;

export function configureOxlint(cwd) {
  // Oxlint exposes spec checks through validation instead of individual rules.
  const rules = { "graphql-analyzer/validation": "error" };
  for (const [id, value] of Object.entries(operationsRecommended)) {
    const name = id.split("/")[1];
    if (oxlintPlugin.rules[name]) rules[`graphql-analyzer/${name}`] = value;
  }
  const jsPlugins = [require.resolve("../../oxlint-plugin/index.js")];
  writeFileSync(
    join(cwd, ".oxlintrc.json"),
    JSON.stringify({ jsPlugins, rules, categories: { correctness: "off" } }),
  );
}

export function runEmbedded(cwd, scope, operations, nodeArgs = [], env = {}) {
  const isOxlint = scope === "oxlint";
  const cli = isOxlint ? [oxlint] : [eslint, "--config", config];
  const start = performance.now();
  const result = spawnSync(
    process.execPath,
    [...nodeArgs, "--import", usage, ...cli, "-f", "json", "operations"],
    {
      cwd,
      env: { ...process.env, ...env, NODE_ENV: "production", BENCH_PLUGIN: scope },
      encoding: "utf8",
      maxBuffer: 32 * 1024 * 1024,
      stdio: ["ignore", "pipe", "pipe", "pipe"],
    },
  );
  const wallMs = performance.now() - start;
  assert.ifError(result.error);
  // A deprecation in every file must produce a nonzero exit and one error per file.
  assert.equal(result.status, 1, result.stderr || result.stdout);
  assert.ok(result.stdout, result.stderr);
  const output = JSON.parse(result.stdout);
  const expected = Array.from({ length: operations }, (_, i) => `operations/lookup${i}.js`);
  const rule = isOxlint ? "graphql-analyzer(no-deprecated)" : `${scope}/no-deprecated`;
  const diagnostics = isOxlint
    ? output.diagnostics.map((d) => [d.filename, d.code])
    : output.flatMap((r) => r.messages.map((m) => [relative(cwd, r.filePath), m.ruleId]));
  assert.equal(isOxlint ? output.number_of_files : output.length, operations);
  assert.deepEqual(
    diagnostics.map(([file, id]) => [file.replaceAll("\\", "/"), id]).sort(),
    expected.map((file) => [file, rule]).sort(),
  );
  return { wallMs, ...JSON.parse(result.output[3]) };
}
