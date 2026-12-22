import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { renderFlamegraph, topFunctions } from "./flamegraph.mjs";

// Pass these flags to the child doing the linting, not the benchmark driver.
export function profile(directory, name, run) {
  const output = resolve(directory);
  mkdirSync(output, { recursive: true });
  const file = `${name}.cpuprofile`;
  run(["--cpu-prof", `--cpu-prof-dir=${output}`, `--cpu-prof-name=${file}`]);
  const data = JSON.parse(readFileSync(join(output, file), "utf8"));
  const html = join(output, `${name}.html`);
  writeFileSync(html, renderFlamegraph(data, name));
  console.log(`\n${html} (${data.samples.length} samples)`);
  for (const { name, file, hits } of topFunctions(data).slice(0, 5)) {
    const percent = ((100 * hits) / data.samples.length).toFixed(1);
    console.log(`  ${percent.padStart(5)}%  ${name}  ${file.split("/").pop()}`);
  }
}
