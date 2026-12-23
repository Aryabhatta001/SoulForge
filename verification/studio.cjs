const fs = require("node:fs");
const assert = require("node:assert/strict");
const vm = require("node:vm");

const elements = {};
const document = {
  querySelector(selector) {
    return elements[selector] ??= {
      replaceChildren(fragment) {
        if (selector === "tbody") this.rows = fragment.rows;
        else this.children = fragment.rows;
      }
    };
  },
  createDocumentFragment() { return {rows: [], append(row) { this.rows.push(row); }}; },
  createElement() {
    return {cells: [], insertCell() { const cell = {}; this.cells.push(cell); return cell; }};
  }
};
const html = fs.readFileSync("studio/index.html", "utf8");
vm.runInNewContext(html.split("<script>")[1].split("</script>")[0], { document });
async function load(data, size = 100) {
  elements.input.files = [{size, text: async () => JSON.stringify(data)}];
  await elements.input.onchange();
}
function assertInvalid() {
  assert.ok(elements.pre.hidden && elements.section.hidden);
  assert.equal(elements["[role=status]"].textContent, "Choose a valid SoulForge job or report up to 16 MB.");
}
async function test() {
  await load(require("../schemas/example.json"));
  assert.match(elements.pre.textContent, /demo/);
  await load(require("../schemas/analysis.json"));
  assert.equal(elements.tbody.rows[0].cells[2].textContent, "greet");
  await load(require("../schemas/invalid.json"));
  assertInvalid();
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
  assert.ok(shown.includes("Version  1"));
  assert.ok(shown.includes("Target  linux-utf8"));
  assert.ok(shown.includes('Expected stderr  ""'));
  const stdout = shown.indexOf("Expected stdout");
  assert.equal(shown[stdout + 1], '"Hello, SoulForge!\\n"');
  assert.equal(shown[stdout + 2], 'Expected stderr  ""');
  assert.equal(shown[stdout + 3], "Exit code  0");
  const evidence = shown.indexOf("Source lines");
  assert.equal(shown[evidence + 1], '6  "Hello, SoulForge!\\n"');
  const python = fs.readFileSync("verification/greeting.py", "utf8").split("\n");
  assert.match(python[5], /^\s+print\(greet\("SoulForge"\)\)$/);

  // Absent stderr/target in behavior contract display "not provided".
  await load({...hashes, version: "1", stdout: "hi", evidence: [], exit_code: 0});
  assert.ok(elements.pre.textContent.split("\n").includes("Version  1"));
  assert.ok(elements.pre.textContent.split("\n").includes("Target  not provided"));
  assert.ok(elements.pre.textContent.split("\n").includes("Expected stderr  not provided"));

  // IR fixture check (expected values typed by hand).
  const ir = JSON.parse(fs.readFileSync("schemas/ir.json", "utf8"));
  await load(ir);
  assert.equal(elements["[role=status]"].textContent, "demo / IR / 1 symbols");
  assert.equal(elements.pre.hidden, true);
  assert.equal(elements.section.hidden, false);
  assert.deepEqual(elements["thead tr"].children.map(cell => cell.textContent), ["ID", "Kind", "Name", "Line"]);
  assert.deepEqual(elements.tbody.rows[0].cells.map(cell => cell.textContent), [0, "FunctionDef", "greet", 1]);
  assert.equal(elements.code.textContent, "03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5");

  // Project fixture check (expected values typed by hand).
  const project = JSON.parse(fs.readFileSync("schemas/project.json", "utf8"));
  await load(project);
  assert.equal(elements["[role=status]"].textContent, "demo / analyzed (rev 3)");
  assert.equal(elements.pre.hidden, false);
  assert.equal(elements.section.hidden, false);
  const projectLines = elements.pre.textContent.split("\n");
  assert.ok(projectLines.includes("ID  demo"));
  assert.ok(projectLines.includes("State  analyzed"));
  assert.ok(projectLines.includes("Revision  3"));
  assert.ok(projectLines.includes("Active action  none"));
  assert.ok(projectLines.includes("Last error  none"));
  assert.ok(projectLines.includes("Artifacts"));
  assert.ok(projectLines.includes("  analysis (390 B)  438b86828addff3f60cba408642fa6c5eb3055f492afe8cee05cb78685b98d24"));
  assert.ok(projectLines.includes("Verification"));
  assert.ok(projectLines.includes("  none"));
  assert.deepEqual(elements["thead tr"].children.map(cell => cell.textContent), ["ID", "Kind", "Name", "Line"]);
  assert.deepEqual(elements.tbody.rows[0].cells.map(cell => cell.textContent), [0, "FunctionDef", "greet", 1]);
  assert.equal(elements.code.textContent, "03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5");

  // Events fixture check (expected values typed by hand).
  const events = JSON.parse(fs.readFileSync("schemas/events.json", "utf8"));
  await load(events);
  assert.equal(elements["[role=status]"].textContent, "demo / 3 events");
  assert.equal(elements.pre.hidden, false);
  assert.equal(elements.section.hidden, true);
  assert.deepEqual(elements.pre.textContent.split("\n"), [
    "#1  |  not recorded  |  imported",
    "#2  |  not recorded  |  started  |  analyze",
    "#3  |  not recorded  |  succeeded  |  analyze  |  artifacts: analysis"
  ]);
  assert.doesNotMatch(elements.pre.textContent, /1970|FunctionDef|greet|symbols/);

  // Non-zero timestamp and failed event formatting.
  await load([
    {version: "1", sequence: 2, timestamp_ms: 1700000000000, job_id: "demo",
      event: {type: "failed", action: "draft", message: "unsupported"}},
    {version: "1", sequence: 1, timestamp_ms: 0, job_id: "demo",
      event: {type: "started", action: "draft"}}
  ]);
  assert.deepEqual(elements.pre.textContent.split("\n"), [
    "#1  |  not recorded  |  started  |  draft",
    "#2  |  2023-11-14T22:13:20.000Z  |  failed  |  draft  |  unsupported"
  ]);

  // Worker-outcome inspection checks (synthetic fixtures, hand-typed expectations).
  const woCompleted = JSON.parse(fs.readFileSync("verification/fixtures/studio/worker-outcome-completed.json", "utf8"));
  await load(woCompleted);
  assert.equal(elements["[role=status]"].textContent, "fixture / worker outcome / candidate reported; verification pending");
  assert.equal(elements.pre.hidden, false);
  assert.equal(elements.section.hidden, true);
  const woCompletedLines = elements.pre.textContent.split("\n");
  assert.ok(woCompletedLines.includes("authority: none"));
  assert.ok(woCompletedLines.includes("Job state (committed)  imported (rev 2)"));
  assert.ok(woCompletedLines.includes("Unfinished action  analyze"));
  assert.ok(woCompletedLines.includes("Reported outcome  candidate reported; verification pending"));
  assert.doesNotMatch(elements.pre.textContent, /\bverified\b|\bapproved\b/i);

  const woFailed = JSON.parse(fs.readFileSync("verification/fixtures/studio/worker-outcome-failed.json", "utf8"));
  await load(woFailed);
  assert.equal(elements["[role=status]"].textContent, "demo / worker outcome / failure reported");
  const woFailedLines = elements.pre.textContent.split("\n");
  assert.ok(woFailedLines.includes("authority: none"));
  assert.ok(woFailedLines.includes("Job state (committed)  analyzed (rev 4)"));
  assert.ok(woFailedLines.includes("Unfinished action  draft"));
  assert.ok(woFailedLines.includes("Diagnostic code  unsupported_source"));
  assert.ok(woFailedLines.includes("Diagnostic line  1"));
  assert.ok(woFailedLines.includes("Retryability (advisory)  not_retryable"));

  const woCancelled = JSON.parse(fs.readFileSync("verification/fixtures/studio/worker-outcome-cancelled.json", "utf8"));
  await load(woCancelled);
  assert.equal(elements["[role=status]"].textContent, "fixture / worker outcome / cleanup reported; termination unverified");
  const woCancelledLines = elements.pre.textContent.split("\n");
  assert.ok(woCancelledLines.includes("authority: none"));
  assert.ok(woCancelledLines.includes("Reported outcome  cleanup reported; termination unverified"));
  assert.ok(woCancelledLines.includes("Request ID  3e41408bec30511eb2f09652c0d54c71"));
  assert.ok(woCancelledLines.includes("Acknowledgement  owned_children_stopped"));
  assert.doesNotMatch(elements.pre.textContent, /job cancelled/i);

  const woMismatch = JSON.parse(fs.readFileSync("verification/fixtures/studio/worker-outcome-mismatch.json", "utf8"));
  await load(woMismatch);
  assert.equal(elements["[role=status]"].textContent, "Error: worker outcome identity mismatch");
  const woMismatchLines = elements.pre.textContent.split("\n");
  assert.ok(woMismatchLines.includes("authority: none"));
  assert.ok(woMismatchLines.includes("  ERROR  job_id mismatch (other-job != fixture)"));
  assert.ok(woMismatchLines.includes("  ERROR  action mismatch (draft != analyze)"));

  // Confirm Studio stays read-only: no innerHTML and no action buttons.
  assert.doesNotMatch(html, /innerHTML|<button/i);

  // Invalid inputs and file size limit (clearing previous worker-outcome display).
  await load(woCompleted);
  assert.equal(elements.pre.hidden, false);
  await load([]);
  assertInvalid();
  await load(woCompleted);
  await load({kind: "worker_outcome_inspection", version: "1", authority: "admin"});
  assertInvalid();
  await load({...ir, symbols: [{id: 0, kind: "Unknown", name: "x", line: 1}]});
  assertInvalid();
  await load({...project, state: "unknown"});
  assertInvalid();
  await load([{version: "1", sequence: 1, timestamp_ms: 0, job_id: "demo", event: {type: "bogus"}}]);
  assertInvalid();
  await load(ir, 16000001);
  assertInvalid();

  console.log("Studio job, inventory, invalid input, contract, verification, IR, project, events and worker-outcome checks passed");
}
test().catch(error => { console.error(error); process.exitCode = 1; });
