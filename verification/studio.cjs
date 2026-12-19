const fs = require("node:fs");
const assert = require("node:assert/strict");
const vm = require("node:vm");

const elements = {};
const document = {
  querySelector(selector) {
    return elements[selector] ??= { replaceChildren(fragment) { this.rows = fragment.rows; } };
  },
  createDocumentFragment() { return {rows: [], append(row) { this.rows.push(row); }}; },
  createElement() {
    return {cells: [], insertCell() { const cell = {}; this.cells.push(cell); return cell; }};
  }
};
const html = fs.readFileSync("studio/index.html", "utf8");
vm.runInNewContext(html.split("<script>")[1].split("</script>")[0], { document });
async function load(data) {
  elements.input.files = [{size: 100, text: async () => JSON.stringify(data)}];
  await elements.input.onchange();
}
async function test() {
  await load(require("../schemas/example.json"));
  assert.match(elements.pre.textContent, /demo/);
  await load(require("../schemas/analysis.json"));
  assert.equal(elements.tbody.rows[0].cells[2].textContent, "greet");
  await load(require("../schemas/invalid.json"));
  assert.ok(elements.pre.hidden && elements.section.hidden);
  const hashes = {source_sha256: "0".repeat(64), rust_sha256: "1".repeat(64)};
  await load({...hashes, version: "1", stdout: "hi", evidence: [], exit_code: 0});
  assert.match(elements.pre.textContent, /"hi"/);
  await load({...hashes, status: "passed", stdout_sha256: "2".repeat(64), images: ["python", "rust"],
    python_container_ms: 100, rust_build_and_run_container_ms: 200});
  assert.match(elements.pre.textContent, /python and rust/);
  // Real greeting contract. Expected text is typed here on purpose so it
  // stays independent of the contract file being displayed.
  const contract = JSON.parse(fs.readFileSync("schemas/contract.json", "utf8"));
  await load(contract);
  const shown = elements.pre.textContent.split("\n");
  assert.equal(elements["[role=status]"].textContent, "Draft contract / Review before approving");
  const stdout = shown.indexOf("Expected stdout");
  assert.equal(shown[stdout + 1], '"Hello, SoulForge!\\n"');
  assert.equal(shown[stdout + 2], "Exit code  0");
  const evidence = shown.indexOf("Source lines");
  assert.equal(shown[evidence + 1], '6  "Hello, SoulForge!\\n"');
  const python = fs.readFileSync("verification/greeting.py", "utf8").split("\n");
  assert.match(python[5], /^\s+print\(greet\("SoulForge"\)\)$/);
  console.log("Studio job, inventory, invalid input, contract and verification checks passed");
}
test().catch(error => { console.error(error); process.exitCode = 1; });
