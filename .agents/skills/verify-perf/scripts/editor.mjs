import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";

export function editor(binary, cwd, _size, operations) {
  const output = execFileSync(binary, [String(operations)], {
    cwd,
    encoding: "utf8",
    timeout: 30000,
  });
  const [ms, edits, diagnostic] = output.trim().split("\n");
  assert.equal(Number(edits), 1000);
  assert.match(diagnostic, /fields-on-correct-type/);
  return {
    ms: Number(ms),
    edits: Number(edits),
    diagnosticCount: Number(edits) / 2,
    diagnostics: [diagnostic],
  };
}
