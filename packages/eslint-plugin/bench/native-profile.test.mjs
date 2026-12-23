import assert from "node:assert/strict";
import test from "node:test";
import { topFunctions } from "./flamegraph.mjs";
import { nativeTree } from "./native-profile.mjs";

test("native phases count weighted samples and share stack prefixes", () => {
  const { phases, nodes } = nativeTree(
    [
      "node;graphql_analyzer_napi::host::NapiAnalysisHost::init_from_config<0000000000000abc>;parse 5",
      "node;NapiAnalysisHost::lint_file;parse 2",
      "node;NapiAnalysisHost::lint_file;parse;some Rust symbol 3",
      "node;NapiAnalysisHost::lint_file 1",
      "node;unrelated 10",
    ].join("\n"),
  );
  assert.deepEqual(phases, { init_from_config: 5, lint_file: 6 });
  assert.equal(nodes.length, 6);
  assert.deepEqual(
    topFunctions({ nodes }).map(({ name, hits }) => [name, hits]),
    [
      ["parse", 7],
      ["some Rust symbol", 3],
      ["lint_file", 1],
    ],
  );
});

test("a profile without the host entry points cannot produce an empty graph", () => {
  assert.throws(() => nativeTree("node;unrelated 2"), /No native host samples/);
});
