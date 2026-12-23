// V8 can record more samples than the sum of the nodes' hit counts.
function analyze({ nodes, samples }) {
  const frames = new Map();
  for (const { id, callFrame, hitCount = 0, children = [] } of nodes) {
    const { functionName, url, lineNumber, columnNumber } = callFrame;
    const file =
      url && lineNumber >= 0 ? `${url}:${lineNumber + 1}:${columnNumber + 1}` : url || "";
    frames.set(id, {
      name: functionName || "(anonymous)",
      file,
      hits: samples ? 0 : hitCount,
      children,
    });
  }
  for (const id of samples ?? []) frames.get(id).hits++;

  const functions = new Map();
  function visit(id) {
    const { name, file, hits, children } = frames.get(id);
    const key = JSON.stringify([name, file]);
    if (!functions.has(key)) functions.set(key, { name, file, hits: 0 });
    functions.get(key).hits += hits;

    const calls = children.map(visit).filter((call) => call.total > 0);
    const total = calls.reduce((sum, call) => sum + call.total, hits);
    return { name, file, hits, total, calls: calls.sort((a, b) => b.total - a.total) };
  }

  const root = visit(nodes[0].id);
  const top = [...functions.values()]
    .filter((fn) => fn.hits)
    .sort((a, b) => b.hits - a.hits)
    .slice(0, 10);
  return { root, top };
}

export function topFunctions(profile) {
  return analyze(profile).top;
}

export function renderFlamegraph(profile, title) {
  // File paths, function names and titles can contain closing script tags.
  const data = JSON.stringify({ title, ...analyze(profile) }).replaceAll("<", "\\u003c");
  return `<!doctype html>
<html lang="en">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>CPU profile</title>
<style>
  body { max-width: 1280px; margin: 32px auto; padding: 0 3%; color: #182934; font: 14px system-ui; }
  h1 { font-size: 24px; margin: 0; }
  h2 { font-size: 18px; }
  p, th, td:last-child { color: #536677; }
  #reset { float: right; padding: 7px 14px; border: 1px solid #c3ced7; border-radius: 5px; background: white; }
  button { cursor: pointer; }
  #viewport { max-height: 52vh; overflow: auto; background: #f3f6f7; }
  #graph { position: relative; }
  #graph button { position: absolute; height: 21px; border: 0; text-align: left; text-indent: 5px; box-shadow: inset -1px 0 white; }
  #graph button:hover, #graph button:focus-visible { outline: 2px solid #142e41; z-index: 1; }
  td, #graph button { padding: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font: 12px monospace; }
  #details { min-height: 3em; overflow-wrap: anywhere; }
  table { border-collapse: collapse; table-layout: fixed; width: 100%; text-align: left; }
  th, td { padding: 6px; border-bottom: 1px solid #dde5e8; }
  th:first-child { width: 29%; }
  th:nth-child(2) { width: 115px; }
</style>
<button id="reset">Reset zoom</button>
<h1></h1>
<p id="caption"></p>
<div id="viewport"><div id="graph"></div></div>
<p id="details" aria-live="polite"></p>
<h2>Top functions by self samples</h2>
<table>
  <thead><tr><th>Function</th><th>Self</th><th>Source</th></tr></thead>
  <tbody></tbody>
</table>
<script>
  const { title, root, top: hottest } = ${data};
  const graph = document.querySelector("#graph");
  const viewport = document.querySelector("#viewport");
  const details = document.querySelector("#details");
  const share = hits => hits + " (" + (100 * hits / (root.total || 1)).toFixed(1) + "%)";
  document.title = document.querySelector("h1").textContent = title;
  document.querySelector("#caption").textContent = root.total + " samples · Width includes callees. Click a frame to zoom.";
  for (const fn of hottest) {
    const row = document.querySelector("tbody").insertRow();
    row.insertCell().textContent = fn.name;
    row.insertCell().textContent = share(fn.hits);
    const source = row.insertCell();
    source.title = fn.file;
    source.textContent = fn.file.split("/").slice(-2).join("/");
  }

  function zoom(frame) {
    graph.replaceChildren();
    const pixels = graph.clientWidth;
    let levels = 0;
    function draw(node, depth, left) {
      const width = 100 * node.total / frame.total;
      levels = Math.max(levels, depth + 1);
      const bar = document.createElement("button");
      bar.style.cssText = "bottom:" + depth * 22 + "px;left:" + left + "%;width:" + width + "%";
      bar.style.background = "hsl(" + (44 - 37 * node.hits / node.total) + " 90% " + (83 - depth % 5 * 4) + "%)";
      bar.textContent = node.name;
      if (width * pixels / 100 < 28) bar.style.color = "transparent";
      bar.onfocus = bar.onmouseenter = () => {
        details.textContent = node.name + " · Total " + share(node.total) + " · Self " + share(node.hits) + " · " + node.file;
      };
      bar.onclick = () => zoom(node);
      graph.append(bar);
      for (const child of node.calls) {
        draw(child, depth + 1, left);
        left += 100 * child.total / frame.total;
      }
    }
    if (frame.total) draw(frame, 0, 0);
    graph.style.height = levels * 22 + "px";
    viewport.scrollTop = viewport.scrollHeight;
    details.textContent = frame.name + " · Total " + share(frame.total);
  }
  document.querySelector("#reset").onclick = () => zoom(root);
  zoom(root);
</script>
</html>`;
}
