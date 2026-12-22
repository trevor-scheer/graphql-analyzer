import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { copyFileSync, mkdtempSync, rmSync, statSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { cpus, tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { writeOperations, writeSchema } from "./project.mjs";

const { values } = parseArgs({
  options: {
    sizes: { type: "string" },
    schema: { type: "string" },
    profile: { type: "string" },
    "native-profile": { type: "string" },
    operations: { type: "string", default: "20" },
    runs: { type: "string" },
    embedded: { type: "boolean" },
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

if (values.schema && (values.sizes || values.embedded)) {
  throw new Error("--schema lints a standalone SDL file. Omit --sizes and --embedded.");
}
const nativeDirectory = values["native-profile"];
if (nativeDirectory && values.profile) {
  throw new Error("Run --native-profile and --profile separately.");
}
const profiling = nativeDirectory || values.profile;
if (profiling && (values.json || values.runs)) {
  throw new Error("Profiling runs once per plugin. Omit --json and --runs.");
}
const sizes = values.schema
  ? [null]
  : (values.sizes ?? (nativeDirectory ? "1000" : "10,100,1000")).split(",").map(positiveInteger);
const operations = positiveInteger(values.operations);
const runs = positiveInteger(values.runs ?? "5");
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
const embedded = values.embedded ? await import("./embedded.mjs") : null;
if (embedded) {
  scopes.push("oxlint");
  environment.oxlint = require("oxlint/package.json").version;
  environment.oxlintPlugin = require("../../oxlint-plugin/package.json").version;
}

function runSample(cwd, scope, workload, nodeArgs = [], env = {}) {
  if (embedded) return { sample: embedded.runEmbedded(cwd, scope, operations, nodeArgs, env) };
  const output = execFileSync(
    process.execPath,
    [...nodeArgs, worker, scope, workload, String(operations)],
    {
      cwd,
      env: { ...process.env, ...env, NODE_ENV: "production" },
      encoding: "utf8",
      stdio: ["ignore", "pipe", "inherit"],
    },
  );
  return JSON.parse(output);
}

function benchmark(cwd, workload) {
  const samples = Object.fromEntries(scopes.map((scope) => [scope, []]));
  let expectedRules;
  // Discard the first round to warm the filesystem cache. Rotate the starting plugin.
  for (let round = 0; round <= runs; round++) {
    const offset = round % scopes.length;
    for (const scope of [...scopes.slice(offset), ...scopes.slice(0, offset)]) {
      const { rules, sample } = runSample(cwd, scope, workload);
      if (rules) {
        // Only the analyzer has a catch-all for unmapped compiler errors.
        const { validation, ...sharedRules } = rules;
        assert.equal(validation, scope === "@graphql-analyzer" ? "error" : undefined);
        expectedRules ??= sharedRules;
        assert.deepEqual(sharedRules, expectedRules, `Mismatched ${workload} presets`);
      }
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
  if (!profiling) console.log(`Medians of ${runs} runs per plugin`);
}
const workloads = values.schema
  ? ["local-schema"]
  : embedded
    ? ["embedded"]
    : ["schema", "operations"];
for (const size of sizes) {
  const cwd = mkdtempSync(join(tmpdir(), "graphql-eslint-bench-"));
  try {
    if (values.schema) {
      copyFileSync(values.schema, join(cwd, "schema.graphql"));
      writeFileSync(join(cwd, ".graphqlrc.yaml"), "schema: schema.graphql\n");
    } else {
      writeSchema(cwd, size);
    }
    const schemaBytes = statSync(join(cwd, "schema.graphql")).size;
    const rows = {};
    for (const workload of workloads) {
      if (workload === "operations" || embedded) {
        writeOperations(cwd, size, operations, values.embedded);
      }
      if (embedded) embedded.configureOxlint(cwd);
      if (profiling) {
        const { profile } = await import("./profile.mjs");
        const { profileNative } = await import("./native-profile.mjs");
        for (const scope of scopes) {
          const name = [scope.replace("@", ""), workload, size].filter(Boolean).join("-");
          if (nativeDirectory) {
            if (scope === "@graphql-eslint") continue;
            profileNative(nativeDirectory, name, (env) => runSample(cwd, scope, workload, [], env));
          } else {
            profile(values.profile, name, (args) => runSample(cwd, scope, workload, args));
          }
        }
        continue;
      }
      const samples = benchmark(cwd, workload);
      for (const [scope, series] of Object.entries(samples)) {
        const metrics = Object.keys(series[0]);
        const medians = Object.fromEntries(
          metrics.map((key) => [key, median(series.map((sample) => sample[key]))]),
        );
        results.push({ size, schemaBytes, workload, scope, medians, samples: series });
        for (const metric of metrics) {
          const row = (rows[`${workload} ${metric}`] ??= {});
          row[scope] = Number(medians[metric].toFixed(1));
        }
      }
    }
    if (!values.json && !profiling) {
      const label = values.schema ?? `${size} record types, ${operations} operations`;
      console.log(`\n${label} (${schemaBytes} bytes)`);
      console.table(rows);
    }
  } finally {
    rmSync(cwd, { recursive: true, force: true });
  }
}
if (values.json) {
  console.log(
    JSON.stringify({ environment, schema: values.schema, operations, runs, results }, null, 2),
  );
}
