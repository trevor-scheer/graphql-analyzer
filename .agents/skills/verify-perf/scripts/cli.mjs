import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { appendFileSync, writeFileSync } from "node:fs";
import { join, relative } from "node:path";

export function prepare(cwd) {
  appendFileSync(
    join(cwd, ".graphqlrc.yaml"),
    "extensions:\n  graphql-analyzer:\n    lint:\n      rules:\n        noDeprecated: error\n",
  );
  writeFileSync(
    join(cwd, "operations", "probe.graphql"),
    'query Probe { record0(id: "1") { missing } }\n',
  );
}

export function cli(binary, cwd, _size, operations) {
  const start = performance.now();
  const result = spawnSync(binary, ["check", "--format", "json"], {
    cwd,
    encoding: "utf8",
    env: { ...process.env, OTEL_TRACES_ENABLED: "false", RUST_LOG: "off" },
    timeout: 60000,
    maxBuffer: 32 * 1024 * 1024,
  });
  const ms = performance.now() - start;

  assert.ifError(result.error);
  assert.equal(result.status, 1, result.stderr);
  const { schema_loaded, success, stats, files } = JSON.parse(result.stdout);
  assert.equal(schema_loaded, true);
  assert.equal(success, false);
  assert.deepEqual(stats, {
    total_files: operations + 1,
    total_errors: operations + 1,
    total_warnings: 0,
    validation_errors: 1,
    lint_errors: operations,
  });
  const expected = Array.from({ length: operations }, (_, i) => `operations/lookup${i}.graphql`);
  expected.push("operations/probe.graphql");
  const diagnostics = files.map(({ file, errors, warnings }) => {
    const path = relative(cwd, file).replaceAll("\\", "/");
    assert.deepEqual(warnings, []);
    assert.equal(errors.length, 1);
    const probe = path === "operations/probe.graphql";
    assert.equal(errors[0].source, probe ? "validation" : "lint");
    assert.equal(errors[0].rule, probe ? "fields-on-correct-type" : "noDeprecated");
    return { path, ...errors[0] };
  });
  assert.deepEqual(
    diagnostics.map((d) => d.path),
    expected.sort(),
  );
  return { ms, diagnostics };
}
