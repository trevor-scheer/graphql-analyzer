import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { renderFlamegraph } from "./flamegraph.mjs";

// Convert pprof's weighted stacks into the same call tree the V8 renderer reads.
export function nativeTree(collapsed) {
  const nodes = [];
  function frame(functionName) {
    const id = nodes.length;
    nodes.push({ id, callFrame: { functionName }, children: [], hitCount: 0 });
    return { id, calls: new Map(), total: 0 };
  }
  const root = frame("NapiAnalysisHost");
  for (const row of collapsed.split("\n")) {
    // Drop the Node/V8 callers and pprof's per-symbol address suffixes.
    const match = row.match(/NapiAnalysisHost::((?:init_from_config|lint_file)\b.*) (\d+)$/);
    if (!match) continue;
    const weight = Number(match[2]);
    let parent = root;
    for (const name of match[1].replaceAll(/<[a-f0-9]{16}>/g, "").split(";")) {
      if (!parent.calls.has(name)) {
        const child = frame(name);
        parent.calls.set(name, child);
        nodes[parent.id].children.push(child.id);
      }
      parent = parent.calls.get(name);
      parent.total += weight;
    }
    nodes[parent.id].hitCount += weight;
  }
  if (!root.calls.size) {
    throw new Error(
      "No native host samples. Try a larger schema and verify the addon has symbols.",
    );
  }
  const phases = Object.fromEntries([...root.calls].map(([name, child]) => [name, child.total]));
  return { nodes, phases };
}

export function profileNative(directory, name, run) {
  if (process.platform !== "linux")
    throw new Error("--native-profile requires Linux and gperftools.");
  const output = resolve(directory);
  mkdirSync(output, { recursive: true });
  const base = join(output, name + "-native");
  const raw = base + ".prof";
  rmSync(raw, { force: true });
  run({
    LD_PRELOAD: ["libprofiler.so.0", process.env.LD_PRELOAD].filter(Boolean).join(":"),
    CPUPROFILE: raw,
    CPUPROFILE_FREQUENCY: "1000",
  });
  if (!existsSync(raw))
    throw new Error("Missing CPU profile. Install gperftools (libprofiler.so.0).");
  const collapsed = execFileSync(
    "google-pprof",
    ["--collapsed", "--focus=NapiAnalysisHost", process.execPath, raw],
    { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 },
  );
  writeFileSync(base + ".folded", collapsed);
  const tree = nativeTree(collapsed);
  writeFileSync(base + ".html", renderFlamegraph(tree, name + " (Rust)"));
  console.log(base + ".html", tree.phases);
}
