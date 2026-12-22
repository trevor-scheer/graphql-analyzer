import assert from "node:assert/strict";
import test from "node:test";
import { renderFlamegraph, topFunctions } from "./flamegraph.mjs";

function frame(id, functionName, children = []) {
  return {
    id,
    callFrame: { functionName, url: "rules.js", lineNumber: 2, columnNumber: 4 },
    children,
  };
}

test("self samples combine the same function under different callers", () => {
  const profile = {
    nodes: [
      frame(1, "root", [2, 3]),
      frame(2, "lint", [4]),
      frame(3, "report", [5]),
      frame(4, "offset"),
      frame(5, "offset"),
    ],
    samples: [4, 2, 4, 5],
  };
  assert.deepEqual(topFunctions(profile), [
    { name: "offset", file: "rules.js:3:5", hits: 3 },
    { name: "lint", file: "rules.js:3:5", hits: 1 },
  ]);
});

test("profile labels cannot close the embedded script", () => {
  const label = "</script><mark>";
  const profile = { nodes: [frame(1, label)], samples: [1] };
  assert.ok(!renderFlamegraph(profile, label).includes(label));
});
