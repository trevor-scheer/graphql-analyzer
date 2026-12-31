#!/usr/bin/env node
import { cli, prepare } from "./cli.mjs";
import { editor } from "./editor.mjs";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { cpus, tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { writeOperations, writeSchema } from "../../../../packages/eslint-plugin/bench/project.mjs";

const [workload, base, next, size = "1000", count = "20", runs = "7"] = process.argv.slice(2);
assert.ok(
  ["schema", "operations", "cli", "editor"].includes(workload) && base && next,
  "Usage: compare.mjs <schema|operations|cli|editor> <base> <candidate> [types] [queries] [pairs]",
);
const [types, queries, pairs] = [size, count, runs].map(Number);
for (const n of [types, queries, pairs]) assert.ok(Number.isSafeInteger(n) && n > 0);

function eslint(binary, cwd) {
  const worker = fileURLToPath(
    new URL("../../../../packages/eslint-plugin/bench/sample.mjs", import.meta.url),
  );
  const output = execFileSync(
    process.execPath,
    [worker, "@graphql-analyzer", workload, count, "--verify"],
    {
      cwd,
      env: { ...process.env, NODE_ENV: "production", NAPI_RS_NATIVE_LIBRARY_PATH: binary },
      encoding: "utf8",
      timeout: 60000,
      maxBuffer: 32 * 1024 * 1024,
    },
  );
  const { diagnostics, sample } = JSON.parse(output);
  return { ms: sample.lintMs, wallMs: sample.wallMs, diagnostics };
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return (sorted[Math.floor((sorted.length - 1) / 2)] + sorted[Math.floor(sorted.length / 2)]) / 2;
}

function side(path) {
  const binary = resolve(path);
  return {
    binary,
    sha256: createHash("sha256").update(readFileSync(binary)).digest("hex"),
    samples: [],
  };
}

const measure = { schema: eslint, operations: eslint, cli, editor }[workload];
const before = side(base);
const after = side(next);
const cwd = mkdtempSync(join(tmpdir(), "graphql-perf-"));
try {
  writeSchema(cwd, types);
  if (workload !== "schema") writeOperations(cwd, types, queries, false);
  if (workload === "cli") prepare(cwd);
  let expected;
  for (let round = 0; round <= pairs; round++) {
    for (const build of round % 2 ? [after, before] : [before, after]) {
      const { diagnostics, ...sample } = measure(build.binary, cwd, types, queries);
      assert.ok(Number.isFinite(sample.ms) && sample.ms > 0);
      assert.ok(Array.isArray(diagnostics) && diagnostics.length > 0);
      expected ??= diagnostics;
      assert.deepEqual(diagnostics, expected);
      if (round) build.samples.push(sample);
    }
  }
  for (const build of [before, after]) {
    const times = build.samples.map((s) => s.ms);
    build.medianMs = median(times);
    build.rangeMs = [Math.min(...times), Math.max(...times)];
  }
  console.log(
    JSON.stringify(
      {
        workload,
        types,
        queries: workload === "schema" ? 0 : queries,
        pairs,
        node: process.version,
        cpu: cpus()[0]?.model,
        verificationFailures: 0,
        diagnosticsPerSample: before.samples[0].diagnosticCount ?? expected.length,
        diagnostics: expected,
        before,
        after,
        changePct: 100 * (after.medianMs / before.medianMs - 1),
        fasterPairs: after.samples.filter((s, i) => s.ms < before.samples[i].ms).length,
      },
      null,
      2,
    ),
  );
} finally {
  rmSync(cwd, { recursive: true, force: true });
}
