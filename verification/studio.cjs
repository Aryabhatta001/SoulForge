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
  assert.ok(woCancelledLines.includes("Job state (committed)  imported (rev 2)"));
  assert.ok(woCancelledLines.includes("Unfinished action  analyze"));
  assert.ok(woCancelledLines.includes("Reported outcome  cleanup reported; termination unverified"));
  assert.ok(woCancelledLines.includes("Request ID  3e41408bec30511eb2f09652c0d54c71"));
  assert.ok(woCancelledLines.includes("Acknowledgement  owned_children_stopped"));
  assert.doesNotMatch(elements.pre.textContent, /job cancelled/i);

  const woMismatch = JSON.parse(fs.readFileSync("verification/fixtures/studio/worker-outcome-mismatch.json", "utf8"));
  await load(woMismatch);
  assert.equal(elements["[role=status]"].textContent, "Error: worker outcome identity mismatch");
  const woMismatchLines = elements.pre.textContent.split("\n");
  assert.ok(woMismatchLines.includes("authority: none"));
  assert.ok(woMismatchLines.includes("Job state (committed)  imported (rev 2)"));
  assert.ok(woMismatchLines.includes("Unfinished action  analyze"));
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

  // Shared job-manifest compatibility check (all 32 cases from job-manifests.json).
  const jobCases = JSON.parse(fs.readFileSync("verification/fixtures/job-manifests.json", "utf8"));
  assert.equal(jobCases.length, 32);
  for (const item of jobCases) {
    await load(item.manifest);
    if (item.accepted) {
      assert.equal(elements["[role=status]"].textContent, "Job manifest", "expected accepted: " + item.name);
      assert.equal(elements.pre.hidden, false, "expected visible pre: " + item.name);
    } else {
      assert.ok(elements.pre.hidden && elements.section.hidden, "expected rejected: " + item.name);
      assert.equal(elements["[role=status]"].textContent, "Choose a valid SoulForge job or report up to 16 MB.", "expected invalid msg: " + item.name);
    }
  }

  // Provisional inventory v2 inspection checks (hand-typed expectations).
  const invV2Valid = JSON.parse(fs.readFileSync("verification/fixtures/studio/inventory-v2-valid.json", "utf8"));
  await load(invV2Valid);
  assert.equal(elements["[role=status]"].textContent, "demo / inventory v2 (provisional, rev 3)");
  assert.equal(elements.pre.hidden, false);
  assert.equal(elements.section.hidden, false);
  const invV2ValidLines = elements.pre.textContent.split("\n");
  assert.ok(invV2ValidLines.includes("PROVISIONAL: inventory v2 contract not approved; authority: none"));
  assert.ok(invV2ValidLines.includes("Job ID  demo"));
  assert.ok(invV2ValidLines.includes("Committed revision  3"));
  assert.ok(invV2ValidLines.includes("Inventory SHA-256  1111111111111111111111111111111111111111111111111111111111111111"));
  assert.deepEqual(elements["thead tr"].children.map(c => c.textContent), ["ID", "Kind", "Qualified Name", "Line"]);
  assert.deepEqual(elements.tbody.rows[0].cells.map(c => c.textContent), [0, "FunctionDef", "greet", 1]);

  const invV2Unknowns = JSON.parse(fs.readFileSync("verification/fixtures/studio/inventory-v2-unknowns.json", "utf8"));
  await load(invV2Unknowns);
  assert.equal(elements["[role=status]"].textContent, "sample-cli / inventory v2 (provisional, rev 4)");
  const invV2UnknownLines = elements.pre.textContent.split("\n");
  assert.ok(invV2UnknownLines.includes("PROVISIONAL: inventory v2 contract not approved; authority: none"));
  assert.ok(invV2UnknownLines.includes("  line 8  argparse_parser  argparse.ArgumentParser"));
  assert.ok(invV2UnknownLines.includes("  line 9  --plugin  type=unknown  default=unknown  required=unknown  help=unknown"));
  assert.ok(invV2UnknownLines.includes("  line 1  [stdlib]  os (os)"));
  assert.ok(invV2UnknownLines.includes("  line 12  importlib.import_module  target=unknown"));
  assert.ok(invV2UnknownLines.includes("  WARNING line 9  [environment]  os.environ.get"));
  assert.ok(invV2UnknownLines.includes("  UNKNOWN line 9  non-constant default argument"));
  assert.deepEqual(elements.tbody.rows[1].cells.map(c => c.textContent), [1, "FunctionDef", "Writer.write", 4]);

  // Malformed wrapper and raw v2 file must still be rejected.
  const invV2Malformed = JSON.parse(fs.readFileSync("verification/fixtures/studio/inventory-v2-malformed.json", "utf8"));
  await load(invV2Valid);
  await load(invV2Malformed);
  assertInvalid();
  const rawInvV2 = JSON.parse(fs.readFileSync("intelligence/proposals/inventory-v2.example.json", "utf8"));
  await load(invV2Valid);
  await load(rawInvV2);
  assertInvalid();

  // Task 1: review-plan view checks (hand-typed expectations).
  const reviewValid = JSON.parse(fs.readFileSync("verification/fixtures/studio/review-plan-valid.json", "utf8"));
  await load(reviewValid);
  assert.equal(elements["[role=status]"].textContent, "demo / review plan / drafted (rev 5)");
  const reviewLines = elements.pre.textContent.split("\n");
  assert.ok(reviewLines.includes("read-only review data; not approval; authority: none"));
  assert.ok(reviewLines.includes("Job ID  demo"));
  assert.ok(reviewLines.includes("Journal revision  5"));
  assert.ok(reviewLines.includes("State (committed)  drafted"));
  assert.ok(reviewLines.includes('  Expected stdout  "Hello, SoulForge!\\n"'));
  assert.ok(reviewLines.includes('  Expected stderr  ""'));
  assert.ok(reviewLines.includes("  Exit code  0"));
  assert.ok(reviewLines.includes("Prior committed verification (separate)"));
  assert.ok(reviewLines.includes("  unknown (no prior committed verification)"));
  assert.deepEqual(elements["thead tr"].children.map(c => c.textContent), ["Kind", "SHA-256", "Bytes"]);
  assert.equal(elements.tbody.rows.length, 4);
  await load(JSON.parse(fs.readFileSync("verification/fixtures/studio/review-plan-malformed.json", "utf8")));
  assertInvalid();

  // Task 2: attempt-plan view checks (hand-typed expectations).
  const attemptValid = JSON.parse(fs.readFileSync("verification/fixtures/studio/attempt-plan-valid.json", "utf8"));
  await load(attemptValid);
  assert.equal(elements["[role=status]"].textContent, "demo / attempt plan / analyze (rev 5)");
  const attemptLines = elements.pre.textContent.split("\n");
  assert.ok(attemptLines.includes("inspection projection; not an enforced retry policy; authority: none"));
  assert.ok(attemptLines.includes("Action  analyze"));
  assert.ok(attemptLines.includes("Requested budget (caller-chosen)  2"));
  assert.ok(attemptLines.includes("Started  2"));
  assert.ok(attemptLines.includes("Succeeded  0"));
  assert.ok(attemptLines.includes("Failed  2"));
  assert.ok(attemptLines.includes("Exhausted  true"));
  assert.ok(attemptLines.includes("State allows action  true"));
  assert.ok(attemptLines.includes("  BLOCKER  requested_budget_exhausted"));
  assert.ok(attemptLines.includes("  BLOCKER  worker_protocol_and_human_review_required"));
  await load(JSON.parse(fs.readFileSync("verification/fixtures/studio/attempt-plan-malformed.json", "utf8")));
  assertInvalid();

  // Task 3: benchmark-report view checks (hand-typed expectations).
  const benchValid = JSON.parse(fs.readFileSync("verification/fixtures/studio/benchmark-report-valid.json", "utf8"));
  await load(benchValid);
  assert.equal(elements["[role=status]"].textContent, "demo / benchmark report (rev 7)");
  const benchLines = elements.pre.textContent.split("\n");
  assert.ok(benchLines.includes("timing record; says nothing about memory use or which is faster"));
  assert.ok(benchLines.includes("Evidence SHA-256  4444444444444444444444444444444444444444444444444444444444444444"));
  assert.ok(benchLines.includes("  Empty container (n=3)  min=110 ms  median=120 ms  max=130 ms"));
  assert.ok(benchLines.includes("  Full workload container (n=3)  min=300 ms  median=310 ms  max=320 ms"));
  assert.ok(benchLines.includes("  Rust compilation (n=3)  min=170 ms  median=180 ms  max=190 ms"));
  assert.ok(benchLines.includes("  Rust compilation  unknown"));
  await load(JSON.parse(fs.readFileSync("verification/fixtures/studio/benchmark-report-malformed.json", "utf8")));
  assertInvalid();

  // Task 4: resource-report view checks (hand-typed expectations).
  const resValid = JSON.parse(fs.readFileSync("verification/fixtures/studio/resource-report-valid.json", "utf8"));
  await load(resValid);
  assert.equal(elements["[role=status]"].textContent, "demo / resource report (rev 7)");
  const resLines = elements.pre.textContent.split("\n");
  assert.ok(resLines.includes("supplied samples; whole-process-tree label and warm/cold claim are not attested; no performance or RAM claim"));
  assert.ok(resLines.includes("Toolchain ID  rustc-1.100.1-python-3.13.14"));
  assert.ok(resLines.includes("Mode: warm paired trials"));
  assert.ok(resLines.includes("Mode: cold paired trials"));
  assert.ok(resLines.includes("    Peak private (n=3)  min=9000000 bytes  median=9100000 bytes  max=9200000 bytes"));
  assert.ok(resLines.includes("    Peak process count (n=3)  min=1 processes  median=1 processes  max=1 processes"));
  assert.ok(resLines.includes("    Cumulative CPU (n=3)  min=15 ms  median=16 ms  max=18 ms"));
  assert.ok(resLines.includes("    Startup (n=3)  min=20 ms  median=22 ms  max=25 ms"));
  assert.ok(resLines.includes("    Executable footprint (n=3)  min=50000000 bytes  median=50000000 bytes  max=50000000 bytes"));
  await load(JSON.parse(fs.readFileSync("verification/fixtures/studio/resource-report-malformed.json", "utf8")));
  assertInvalid();

  // Task 5: recovery-plan view checks (hand-typed expectations).
  const recValid = JSON.parse(fs.readFileSync("verification/fixtures/studio/recovery-plan-valid.json", "utf8"));
  await load(recValid);
  assert.equal(elements["[role=status]"].textContent, "demo / recovery plan / review_lock");
  const recLines = elements.pre.textContent.split("\n");
  assert.ok(recLines.includes("read-only recovery observation; authority: none"));
  assert.ok(recLines.includes("Lock observed  true"));
  assert.ok(recLines.includes("Uncommitted outputs  analysis_directory"));
  assert.ok(recLines.includes("Recommendation  review_lock"));
  assert.ok(recLines.includes("  unknown"));
  await load(JSON.parse(fs.readFileSync("verification/fixtures/studio/recovery-plan-malformed.json", "utf8")));
  assertInvalid();

  // Experience ledger view (synthetic fixture, hand-typed expectations).
  const expValid = JSON.parse(fs.readFileSync("verification/fixtures/studio/experience-report-valid.json", "utf8"));
  await load(expValid);
  assert.equal(elements["[role=status]"].textContent, "demo / lessons / 4 retained (rev 9)");
  const expLines = elements.pre.textContent.split("\n");
  assert.ok(expLines.includes("read-only lesson metadata for this job only; no lesson is approved for reuse; authority: none"));
  assert.ok(expLines.includes("  proposed 1 / stale 1 / expired 1 / revoked 1"));
  assert.ok(expLines.includes("Reuse source  none (no approved reuse exists)"));
  assert.ok(expLines.includes("  Status  proposed (retained metadata; not approved for reuse)"));
  assert.ok(expLines.includes("  Status  stale (job or verification changed; not reusable)"));
  assert.ok(expLines.includes("  Status  expired (not reusable)"));
  assert.ok(expLines.includes("  Status  revoked (evidence retained; not reusable)"));
  assert.ok(expLines.includes("  Expires (UTC)  2023-11-14T22:13:20.000Z"));
  assert.ok(expLines.includes("Not available in core: approve for reuse, reject, delete, rollback."));
  assert.ok(expLines.filter(l => l.startsWith("  Status  ")).every(l => /not (approved for reuse|reusable)/.test(l)));
  await load(JSON.parse(fs.readFileSync("verification/fixtures/studio/experience-report-malformed.json", "utf8")));
  assertInvalid();
  await load({...expValid, authority: "core"});
  assertInvalid();
  await load({...expValid, proposals: [expValid.proposals[0], expValid.proposals[0]]});
  assertInvalid();
  await load({...expValid, proposals: [{...expValid.proposals[0], note: "token=abc"}]});
  assertInvalid();
  await load({...expValid, proposals: []});
  assert.equal(elements["[role=status]"].textContent, "demo / lessons / 0 retained (rev 9)");
  assert.ok(elements.pre.textContent.split("\n").includes("No retained lesson proposals."));

  // Module graph views (captured core output; hand-typed expectations).
  const gp = JSON.parse(fs.readFileSync("verification/fixtures/studio/graph-plan-captured.json", "utf8"));
  await load(gp);
  assert.equal(elements["[role=status]"].textContent, "module graph / 2 modules / 4 blockers");
  let gl = elements.pre.textContent.split("\n");
  assert.ok(gl.includes("Source bundle  not bound (graph file only; module hashes not checked against source)"));
  assert.ok(gl.includes("Dependency order  greetings -> main"));
  assert.ok(gl.includes("  BLOCKED  unreviewed_dep 2.0.0  license MIT  sha256 " + "4".repeat(64)));
  assert.ok(gl.includes("  UNKNOWN  dynamic_feature"));
  assert.ok(gl.includes("Import edges  not included in core output"));
  assert.equal(elements.tbody.rows.length, 2);
  assert.equal(elements.tbody.rows[1].cells[0].textContent, "main (entry)");
  const cyclic = {...gp, dependency_order: null, matched_allowlist: [], unmatched_dependencies: [], unresolved_imports: [],
    blockers: ["cyclic_module_graph", "source_bundle_and_dependency_provenance_unverified", "human_and_consumer_review_required"]};
  await load(cyclic);
  assert.ok(elements.pre.textContent.split("\n").includes("Dependency order  none (CYCLE: no dependency-first order exists)"));
  for (const bad of [
    {...gp, authority: "core"},
    {...gp, dependency_order: null},
    {...cyclic, dependency_order: ["greetings", "main"]},
    {...gp, unmatched_dependencies: []},
    {...gp, blockers: gp.blockers.filter(b => b !== "human_and_consumer_review_required")},
    {...gp, entry_module: "absent"},
    {...gp, module_evidence: [gp.module_evidence[0], gp.module_evidence[0]]},
    {...gp, module_evidence: [{...gp.module_evidence[0], relative_path: "../escape.py"}, gp.module_evidence[1]]},
    {...gp, extra: true}
  ]) {
    await load(bad);
    assertInvalid();
  }
  const bg = JSON.parse(fs.readFileSync("verification/fixtures/studio/bundle-graph-captured.json", "utf8"));
  await load(bg);
  assert.equal(elements["[role=status]"].textContent, "greeting / bundle graph / 2 modules / 2 blockers");
  assert.ok(elements.pre.textContent.split("\n").includes("Source bundle  greeting (paths and hashes checked against copied snapshot)"));
  await load({...bg, plan: gp});
  assertInvalid();
  const ar = JSON.parse(fs.readFileSync("verification/fixtures/studio/adapter-registry-captured.json", "utf8"));
  await load(ar);
  assert.equal(elements["[role=status]"].textContent, "adapter registry / 2 limited / 7 unsupported");
  const al = elements.pre.textContent.split("\n");
  assert.ok(al.includes("declared adapter capability limits; not a support or compatibility claim; authority: none"));
  assert.ok(al.some(l => l.startsWith("FIXTURE ASSEMBLY ONLY  python_multi_file  ")));
  assert.ok(al.some(l => l.startsWith("UNSUPPORTED  node_js  ")));
  await load({...ar, adapters: [{...ar.adapters[0], status: "stable"}]});
  assertInvalid();
  await load({...ar, authority: "core"});
  assertInvalid();

  console.log("Studio job, inventory, invalid input, contract, verification, IR, project, events, worker-outcome, job-manifest (32), provisional inventory-v2, review-plan, attempt-plan, benchmark-report, resource-report, recovery-plan, experience-ledger, module-graph and adapter-registry checks passed");
}
test().catch(error => { console.error(error); process.exitCode = 1; });
