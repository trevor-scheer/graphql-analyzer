import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { createRequire } from "node:module";
import { cpus, tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { writeOperations, writeSchema } from "./project.mjs";

const { values } = parseArgs({
  options: {
    sizes: { type: "string", default: "10,100,1000" },
    operations: { type: "string", default: "20" },
    runs: { type: "string", default: "5" },
    json: { type: "boolean" },
  },
});

function positiveInteger(value) {
  const n = Number(value);
  if (!Number.isSafeInteger(n) || n < 1) {
    throw new Error(`Expected a positive integer, got "${value}"`);
  }
  return n;
}

const sizes = values.sizes.split(",").map(positiveInteger);
const operations = positiveInteger(values.operations);
const runs = positiveInteger(values.runs);
const require = createRequire(import.meta.url);
const environment = {
  revision:
    spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout?.trim() || "unknown",
  node: process.version,
  platform: `${process.platform}-${process.arch}`,
  cpu: cpus()[0]?.model,
  eslint: require("eslint-v9/package.json").version,
  analyzer: require("../package.json").version,
  graphqlEslint: require("@graphql-eslint/eslint-plugin/package.json").version,
};
const worker = fileURLToPath(new URL("sample.mjs", import.meta.url));
const scopes = ["@graphql-analyzer", "@graphql-eslint"];

function benchmark(cwd, workload) {
  const samples = Object.fromEntries(scopes.map((scope) => [scope, []]));
  let expectedRules;
  // Discard a pair to prime the filesystem cache. Alternate which plugin runs first.
  for (let round = 0; round <= runs; round++) {
    for (const scope of round % 2 ? scopes : [...scopes].reverse()) {
      const output = execFileSync(process.execPath, [worker, scope, workload, String(operations)], {
        cwd,
        env: { ...process.env, NODE_ENV: "production" },
        encoding: "utf8",
        stdio: ["ignore", "pipe", "inherit"],
      });
      const { rules, sample } = JSON.parse(output);
      expectedRules ??= rules;
      assert.deepEqual(rules, expectedRules, `Mismatched ${workload} presets`);
      if (round > 0) samples[scope].push(sample);
    }
  }
  return samples;
}

function median(numbers) {
  const sorted = [...numbers].sort((a, b) => a - b);
  const mid = Math.floor(sorted.length / 2);
  return sorted.length % 2 ? sorted[mid] : (sorted[mid - 1] + sorted[mid]) / 2;
}

const results = [];
if (!values.json) {
  console.log(environment);
  console.log(`Medians of ${runs} runs. Operations workload: ${operations} files.`);
}
for (const size of sizes) {
  const cwd = mkdtempSync(join(tmpdir(), "graphql-eslint-bench-"));
  try {
    const schemaBytes = writeSchema(cwd, size);
    const rows = [];
    for (const workload of ["schema", "operations"]) {
      if (workload === "operations") writeOperations(cwd, size, operations);
      const samples = benchmark(cwd, workload);
      for (const [scope, series] of Object.entries(samples)) {
        const metrics = Object.keys(series[0]);
        const medians = Object.fromEntries(
          metrics.map((key) => [key, median(series.map((sample) => sample[key]))]),
        );
        results.push({ size, schemaBytes, workload, scope, medians, samples: series });
        rows.push({
          workload,
          scope,
          ...Object.fromEntries(metrics.map((key) => [key, Number(medians[key].toFixed(1))])),
        });
      }
    }
    if (!values.json) {
      console.log(`\n${size} record types (${schemaBytes} bytes)`);
      console.table(rows);
    }
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}
if (values.json) console.log(JSON.stringify({ environment, operations, runs, results }, null, 2));
