// Live Studio consumer check: run the real native CLI on a disposable workspace,
// then load every JSON it emits through the real studio/index.html file handler.
// No hand-written fixtures are used here; expected text is typed on purpose so it
// stays independent of the producer output.
//
// Usage (repository root, after `cargo build --locked`):
//   node verification/studio_live.cjs
// Optional:
//   SOULFORGE_BIN=path/to/soulforge   use a specific CLI build
//   SOULFORGE_CONTAINER_TEST=1        also run Docker verify/export (needs
//                                     python:3.13-slim and rust:1.90-slim)
// The crash case replaces the Python worker with a sleeping stub on PATH and
// SIGKILLs the CLI; it is skipped on Windows and reported as SKIP.
"use strict";
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const vm = require("node:vm");
const crypto = require("node:crypto");
const assert = require("node:assert/strict");
const {spawn, spawnSync} = require("node:child_process");

const root = path.resolve(__dirname, "..");
const exe = process.platform === "win32" ? "soulforge.exe" : "soulforge";
const bin = process.env.SOULFORGE_BIN || path.join(root, "target", "debug", exe);
if (!fs.existsSync(bin)) {
  console.error("CLI not found at " + bin + "; run `cargo build --locked` first");
  process.exit(2);
}
const greeting = path.join(root, "verification", "greeting.py");
const GREETING_SHA = "03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5";
const HELLO_SHA = "a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9";
const RUN = "2d30397adb29400da1e98541bfc43b60";
const INVALID = "Choose a valid SoulForge job or report up to 16 MB.";
const results = [];

// Same minimal DOM stand-in as verification/studio.cjs.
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
const html = fs.readFileSync(path.join(root, "studio", "index.html"), "utf8");
vm.runInNewContext(html.split("<script>")[1].split("</script>")[0], {document});

async function loadText(text) {
  elements.input.files = [{size: Buffer.byteLength(text), text: async () => text}];
  await elements.input.onchange();
  return {
    status: elements["[role=status]"].textContent,
    lines: elements.pre.hidden ? [] : elements.pre.textContent.split("\n"),
    rows: elements.section.hidden ? [] : (elements.tbody.rows || [])
  };
}

const ws = fs.mkdtempSync(path.join(os.tmpdir(), "soulforge-live-"));
const workspace = path.join(ws, "ws");
function cli(args, env) {
  const r = spawnSync(bin, args, {cwd: ws, encoding: "utf8", env: env || process.env});
  return {code: r.status, out: r.stdout, err: r.stderr};
}
function ok(args, env) {
  const r = cli(args, env);
  assert.equal(r.code, 0, args.join(" ") + " failed: " + r.err);
  return r.out;
}
function sha(file) { return crypto.createHash("sha256").update(fs.readFileSync(file)).digest("hex"); }
async function step(name, fn) {
  await fn();
  results.push("PASS " + name);
}
function wsArgs(...rest) { return [...rest, "--workspace", workspace]; }

// Experience ledger on the verified `greet` job (v0.1.3). Needs a committed
// verification, so it runs only with SOULFORGE_CONTAINER_TEST=1.
function lessonFor(job, kind) {
  const status = JSON.parse(ok(wsArgs("status", job, "--json")));
  const events = path.join(workspace, "projects", "job-" + job, ".soulforge", "events");
  const verifyRevision = 7;
  const event = fs.readFileSync(path.join(events, String(verifyRevision).padStart(8, "0") + ".json"));
  return {
    version: "1", job_id: job, revision: status.revision,
    source_sha256: status.verification.source_sha256,
    rust_sha256: status.artifacts.find(a => a.kind === "rust").sha256,
    verified_stdout_sha256: status.verification.stdout_sha256,
    verification_revision: verifyRevision,
    evidence_sha256: crypto.createHash("sha256").update(event).digest("hex"),
    event_id: crypto.randomBytes(16).toString("hex"), lesson_id: crypto.randomBytes(16).toString("hex"),
    strategy_version: "greeting-static-v1", kind, expires_at_ms: Date.now() + 7 * 86400000
  };
}
function writeLesson(name, proposal) {
  const file = path.join(ws, name);
  fs.writeFileSync(file, JSON.stringify(proposal));
  return {file, digest: sha(file)};
}
async function lessonChecks() {
  const first = lessonFor("greet", "review_before_retry");
  const a = writeLesson("lesson-a.json", first);
  const record = (job, l, revision) => cli(wsArgs("record-lesson", job, l.file, "--approve",
    "--revision", String(revision), "--proposal-sha256", l.digest));
  await step("lessons: storage requires --approve", async () => {
    assert.notEqual(cli(wsArgs("record-lesson", "greet", a.file, "--revision", "7", "--proposal-sha256", a.digest)).code, 0);
  });
  await step("lessons: approved proposal retained with provenance", async () => {
    assert.equal(record("greet", a, 7).code, 0);
    const v = await loadText(ok(wsArgs("list-lessons", "greet")));
    assert.equal(v.status, "greet / lessons / 1 retained (rev 7)");
    assert.ok(v.lines.includes("  Status  proposed (retained metadata; not approved for reuse)"));
    assert.ok(v.lines.includes("  Provenance: verification event revision  7"));
    assert.ok(v.lines.includes("  Proposal SHA-256  " + a.digest));
    assert.ok(v.lines.includes("Reuse source  none (no approved reuse exists)"));
  });
  await step("lessons: identical replay is idempotent", async () => {
    assert.equal(record("greet", a, 7).code, 0);
    assert.equal((await loadText(ok(wsArgs("list-lessons", "greet")))).status, "greet / lessons / 1 retained (rev 7)");
  });
  await step("lessons: free-form field rejected (no unredacted text)", async () => {
    const leak = writeLesson("lesson-leak.json", {...lessonFor("greet", "review_before_retry"), note: "token=abc"});
    assert.notEqual(record("greet", leak, 7).code, 0);
  });
  await step("lessons: no cross-project leakage", async () => {
    ok(wsArgs("import", "other", greeting));
    ok(wsArgs("analyze", "other"));
    ok(wsArgs("draft", "other"));
    ok(wsArgs("verify", "other", "--approve"));
    assert.notEqual(record("other", a, 7).code, 0);
    // Relabelled copy still carries greet's verification event digest.
    const relabelled = writeLesson("lesson-relabelled.json", {...first, job_id: "other"});
    assert.notEqual(record("other", relabelled, 7).code, 0);
    const v = await loadText(ok(wsArgs("list-lessons", "other")));
    assert.equal(v.status, "other / lessons / 0 retained (rev 7)");
  });
  const b = writeLesson("lesson-b.json", lessonFor("greet", "preserve_input_and_lock"));
  assert.equal(record("greet", b, 7).code, 0);
  await step("lessons: revocation needs approval and matching digest", async () => {
    assert.notEqual(cli(wsArgs("revoke-lesson", "greet", JSON.parse(fs.readFileSync(b.file)).lesson_id,
      "--proposal-sha256", b.digest)).code, 0);
    assert.notEqual(cli(wsArgs("revoke-lesson", "greet", JSON.parse(fs.readFileSync(b.file)).lesson_id,
      "--approve", "--proposal-sha256", a.digest)).code, 0);
  });
  await step("lessons: revoked lesson retained, not reusable, not re-recordable", async () => {
    ok(wsArgs("revoke-lesson", "greet", JSON.parse(fs.readFileSync(b.file)).lesson_id, "--approve",
      "--proposal-sha256", b.digest));
    assert.notEqual(record("greet", b, 7).code, 0);
    const v = await loadText(ok(wsArgs("list-lessons", "greet")));
    assert.ok(v.lines.includes("  proposed 1 / stale 0 / expired 0 / revoked 1"));
  });
}

async function main() {
  ok(["init", workspace]);
  ok(wsArgs("import", "greet", greeting));
  const source = path.join(workspace, "projects", "job-greet", "source.py");

  await step("imported status", async () => {
    const v = await loadText(ok(wsArgs("status", "greet", "--json")));
    assert.equal(v.status, "greet / imported (rev 1)");
    assert.ok(v.lines.includes("Active action  none"));
  });
  await step("imported recovery-plan", async () => {
    const v = await loadText(ok(wsArgs("recovery-plan", "greet")));
    assert.equal(v.status, "greet / recovery plan / no_issue_observed");
    assert.ok(v.lines.some(l => l.includes("authority: none")));
  });

  ok(wsArgs("analyze", "greet"));
  await step("analyzed status", async () => {
    const v = await loadText(ok(wsArgs("status", "greet", "--json")));
    assert.equal(v.status, "greet / analyzed (rev 3)");
  });
  await step("analysis artifact", async () => {
    const v = await loadText(fs.readFileSync(path.join(workspace, "artifacts", "job-greet", "analysis.json"), "utf8"));
    assert.equal(v.status, "greet / 1 entries");
    assert.equal(v.rows[0].cells[2].textContent, "greet");
  });
  await step("IR", async () => {
    const v = await loadText(ok(wsArgs("ir", "greet")));
    assert.equal(v.status, "greet / IR / 1 symbols");
  });
  await step("events after analyze", async () => {
    const v = await loadText(ok(wsArgs("events", "greet")));
    assert.equal(v.status, "greet / 3 events");
  });

  ok(wsArgs("draft", "greet"));
  await step("drafted status", async () => {
    const v = await loadText(ok(wsArgs("status", "greet", "--json")));
    assert.equal(v.status, "greet / drafted (rev 5)");
  });
  await step("draft contract", async () => {
    const v = await loadText(fs.readFileSync(path.join(workspace, "artifacts", "job-greet", "draft", "contract.json"), "utf8"));
    assert.equal(v.status, "Draft contract / Review before approving");
    assert.ok(v.lines.includes("\"Hello, SoulForge!\\n\""));
  });
  await step("attempt-plan", async () => {
    const v = await loadText(ok(wsArgs("attempt-plan", "greet", "--action", "analyze", "--max-attempts", "3")));
    assert.equal(v.status, "greet / attempt plan / analyze (rev 5)");
  });
  await step("review-plan", async () => {
    const v = await loadText(ok(wsArgs("review-plan", "greet")));
    assert.equal(v.status, "greet / review plan / drafted (rev 5)");
    assert.ok(v.lines.some(l => l.includes("not approval")));
  });

  // Inventory v2 producer (Python worker) + native provisional inspection.
  const py = process.platform === "win32" ? ["py", ["-3.13", "-I"]] : ["python3", ["-I"]];
  const inv = spawnSync(py[0], [...py[1], path.join(root, "intelligence", "worker.py"), "inventory", "greet",
    "--workspace", workspace], {cwd: ws, encoding: "utf8"});
  assert.equal(inv.status, 0, "worker inventory failed: " + inv.stderr);
  await step("inventory v2 inspection (provisional)", async () => {
    const v = await loadText(ok(wsArgs("inspect-inventory-v2", "greet")));
    assert.equal(v.status, "greet / inventory v2 (provisional, rev 5)");
    assert.ok(v.lines.includes("PROVISIONAL: inventory v2 contract not approved; authority: none"));
  });
  await step("raw inventory v2 still rejected", async () => {
    const v = await loadText(fs.readFileSync(path.join(workspace, "artifacts", "job-greet", "inventory.json"), "utf8"));
    assert.equal(v.status, INVALID);
  });

  // Approval gate: verify/export must refuse without --approve.
  await step("verify refuses without --approve", async () => {
    assert.notEqual(cli(wsArgs("verify", "greet")).code, 0);
  });
  await step("export refuses without --approve", async () => {
    assert.notEqual(cli(wsArgs("export", "greet")).code, 0);
  });

  if (process.env.SOULFORGE_CONTAINER_TEST === "1") {
    const report = ok(wsArgs("verify", "greet", "--approve"));
    await step("Docker verify (approved)", async () => {
      const v = await loadText(report);
      assert.equal(v.status, "Recorded verification result / Passed");
      assert.equal(JSON.parse(report).stdout_sha256, HELLO_SHA);
      assert.equal((await loadText(ok(wsArgs("status", "greet", "--json")))).status, "greet / verified (rev 7)");
    });
    await lessonChecks();
    ok(wsArgs("export", "greet", "--approve"));
    await step("lessons: export makes the proposal stale", async () => {
      const v = await loadText(ok(wsArgs("list-lessons", "greet")));
      assert.equal(v.status, "greet / lessons / 2 retained (rev 9)");
      assert.equal(v.lines.filter(l => l === "  Status  stale (job or verification changed; not reusable)").length, 1);
      assert.equal(v.lines.filter(l => l === "  Status  revoked (evidence retained; not reusable)").length, 1);
    });
    await step("export (approved)", async () => {
      const zip = path.join(workspace, "artifacts", "job-greet", "verified.zip");
      assert.ok(fs.statSync(zip).size > 0);
      assert.equal((await loadText(ok(wsArgs("status", "greet", "--json")))).status, "greet / exported (rev 9)");
      assert.equal((await loadText(ok(wsArgs("events", "greet")))).status, "greet / 9 events");
      results.push("INFO verified.zip sha256 " + sha(zip));
    });
  } else {
    results.push("SKIP Docker verify/export (set SOULFORGE_CONTAINER_TEST=1)");
  }

  await step("original source bytes unchanged", async () => {
    assert.equal(sha(source), GREETING_SHA);
  });

  // Crash during analyze: committed state must stay imported, lock retained,
  // and a reported "completed" outcome must not be shown as committed.
  if (process.platform === "win32") {
    results.push("SKIP crash during analyze (POSIX stub and SIGKILL only)");
  } else {
    ok(wsArgs("import", "crash", greeting));
    const stub = path.join(ws, "stub");
    fs.mkdirSync(stub);
    fs.writeFileSync(path.join(stub, "python3"), "#!/bin/sh\nexec sleep 60\n", {mode: 0o755});
    const lock = path.join(workspace, "projects", "job-crash", ".soulforge", "lock");
    const child = spawn(bin, wsArgs("analyze", "crash"), {
      cwd: ws, stdio: "ignore", detached: true,
      env: {...process.env, PATH: stub + path.delimiter + process.env.PATH}
    });
    const deadline = Date.now() + 10000;
    while (!fs.existsSync(lock) && Date.now() < deadline) await new Promise(r => setTimeout(r, 50));
    await new Promise(r => setTimeout(r, 300));
    process.kill(-child.pid, "SIGKILL"); // whole group: CLI and stub worker
    await new Promise(r => child.once("exit", r));
    await step("crash: lock retained and committed state unchanged", async () => {
      assert.ok(fs.existsSync(lock));
      const v = await loadText(ok(wsArgs("status", "crash", "--json")));
      assert.equal(v.status, "crash / imported (rev 2)");
      assert.ok(v.lines.includes("Active action  analyze"));
    });
    await step("crash: recovery-plan asks for lock review", async () => {
      const v = await loadText(ok(wsArgs("recovery-plan", "crash")));
      assert.equal(v.status, "crash / recovery plan / review_lock");
    });
    await step("crash: second writer refused while locked", async () => {
      const r = cli(wsArgs("analyze", "crash"));
      assert.notEqual(r.code, 0);
      assert.match(r.err, /locked/);
    });
    const handoff = JSON.parse(fs.readFileSync(path.join(root, "schemas", "worker-outcome-handoff.json"), "utf8"));
    handoff.job_id = "crash";
    const report = path.join(ws, "handoff-crash.json");
    fs.writeFileSync(report, JSON.stringify(handoff));
    await step("crash: reported completion kept distinct from committed state", async () => {
      const v = await loadText(ok(wsArgs("inspect-worker-outcome", "crash", report,
        "--revision", "2", "--run-id", RUN, "--action", "analyze")));
      assert.equal(v.status, "crash / worker outcome / candidate reported; verification pending");
      assert.ok(v.lines.includes("Job state (committed)  imported (rev 2)"));
      assert.doesNotMatch(v.lines.join("\n"), /\bverified\b|\bapproved\b/i);
    });
    await step("crash: wrong run ID rejected by core", async () => {
      assert.notEqual(cli(wsArgs("inspect-worker-outcome", "crash", report,
        "--revision", "2", "--run-id", RUN.slice(0, -1) + "1", "--action", "analyze")).code, 0);
    });
    await step("crash: source bytes unchanged", async () => {
      assert.equal(sha(path.join(workspace, "projects", "job-crash", "source.py")), GREETING_SHA);
    });
  }

  // Bounded static retry: a real no-child spawn failure (worker not on PATH),
  // reviewed retries up to the fixed three-start budget, then a safe stop.
  const empty = path.join(ws, "empty-path");
  fs.mkdirSync(empty);
  const noWorker = {...process.env, PATH: empty};
  const rev = (job) => JSON.parse(ok(wsArgs("status", job, "--json"))).revision;
  const retry = (job, revision, digest, env) => cli(wsArgs("retry-static", job, "--action", "analyze", "--approve",
    "--revision", String(revision), "--source-sha256", digest), env);
  ok(wsArgs("import", "budget", greeting));
  await step("retry: spawn failure keeps committed state", async () => {
    const r = cli(wsArgs("analyze", "budget"), noWorker);
    assert.equal(r.code, 1);
    assert.match(r.err, /worker_spawn_failed/);
    assert.equal((await loadText(ok(wsArgs("status", "budget", "--json")))).status, "budget / imported (rev 3)");
  });
  await step("retry: two reviewed retries consume the budget", async () => {
    for (const expected of [5, 7]) {
      assert.equal(retry("budget", rev("budget"), GREETING_SHA, noWorker).code, 1);
      assert.equal(rev("budget"), expected);
    }
  });
  await step("retry: exhausted budget refuses even with a working worker", async () => {
    const r = retry("budget", rev("budget"), GREETING_SHA);
    assert.equal(r.code, 1);
    assert.match(r.err, /budget exhausted/);
    const v = await loadText(ok(wsArgs("status", "budget", "--json")));
    assert.equal(v.status, "budget / imported (rev 7)");
  });
  await step("retry: Studio shows exhausted attempt budget", async () => {
    const v = await loadText(ok(wsArgs("attempt-plan", "budget", "--action", "analyze", "--max-attempts", "3")));
    assert.equal(v.status, "budget / attempt plan / analyze (rev 7)");
    for (const line of ["Started  3", "Failed  3", "Remaining  0", "Exhausted  true"]) assert.ok(v.lines.includes(line), line);
  });
  ok(wsArgs("import", "recover", greeting));
  assert.equal(cli(wsArgs("analyze", "recover"), noWorker).code, 1);
  await step("retry: stale revision and wrong digest rejected", async () => {
    const current = rev("recover");
    assert.match(retry("recover", current - 1, GREETING_SHA).err, /differs from current job/);
    assert.match(retry("recover", current, "1" + GREETING_SHA.slice(1)).err, /differs from current job/);
  });
  await step("retry: reviewed retry commits normally", async () => {
    assert.equal(retry("recover", rev("recover"), GREETING_SHA).code, 0);
    assert.equal((await loadText(ok(wsArgs("status", "recover", "--json")))).status, "recover / analyzed (rev 5)");
    for (const job of ["budget", "recover"]) {
      assert.equal(sha(path.join(workspace, "projects", "job-" + job, "source.py")), GREETING_SHA);
    }
  });

  // Multi-file (v0.2): real graph planning, bundle binding and adapter limits.
  const schemas = path.join(root, "schemas");
  await step("graph-plan: shared example shows blockers", async () => {
    const v = await loadText(ok(["graph-plan", path.join(schemas, "module-graph.json")]));
    assert.equal(v.status, "module graph / 2 modules / 4 blockers");
    assert.ok(v.lines.includes("  UNKNOWN  dynamic_feature"));
  });
  await step("graph-plan: cycle has no dependency order", async () => {
    const graph = JSON.parse(fs.readFileSync(path.join(schemas, "module-graph.json"), "utf8"));
    graph.modules[1].imports = ["main"];
    Object.assign(graph, {dependencies: [], allowlist: [], unresolved_imports: []});
    const file = path.join(ws, "cyclic-graph.json");
    fs.writeFileSync(file, JSON.stringify(graph));
    const v = await loadText(ok(["graph-plan", file]));
    assert.ok(v.lines.includes("Dependency order  none (CYCLE: no dependency-first order exists)"));
    assert.ok(v.lines.includes("  BLOCKER  cyclic_module_graph"));
  });
  const manifest = path.join(schemas, "bundle-greeting-manifest.json");
  const bundleGraph = path.join(schemas, "bundle-greeting-graph.json");
  ok(wsArgs("bundle-import", manifest, path.join(schemas, "fixtures", "bundle-greeting"), "--approve",
    "--manifest-sha256", sha(manifest)));
  await step("bundle-graph: graph bound to copied source snapshot", async () => {
    const v = await loadText(ok(wsArgs("bundle-graph", "greeting", bundleGraph)));
    assert.equal(v.status, "greeting / bundle graph / 2 modules / 2 blockers");
    assert.ok(v.lines.includes("Source bundle  greeting (paths and hashes checked against copied snapshot)"));
    assert.ok(v.lines.includes("  BLOCKER  dependency_provenance_unverified"));
  });
  await step("bundle-graph: changed copied source refused", async () => {
    const copied = path.join(workspace, "bundles", "bundle-greeting", "files", "greetings.py");
    const original = fs.readFileSync(copied);
    fs.appendFileSync(copied, "# changed\n");
    try {
      const r = cli(wsArgs("bundle-graph", "greeting", bundleGraph));
      assert.notEqual(r.code, 0);
      assert.equal((await loadText(r.out)).status, INVALID);
    } finally {
      fs.writeFileSync(copied, original);
    }
    assert.equal(cli(wsArgs("bundle-graph", "greeting", bundleGraph)).code, 0);
  });
  await step("adapter-registry: unsupported adapters flagged", async () => {
    const v = await loadText(ok(["adapter-registry"]));
    assert.equal(v.status, "adapter registry / 2 limited / 7 unsupported");
    for (const id of ["node_js", "desktop_ui", "java_csharp", "c_cpp", "hardware"]) {
      assert.ok(v.lines.some(l => l.startsWith("UNSUPPORTED  " + id + "  ")), id);
    }
  });

  // Changed input: core fails closed with no JSON; Studio must not show a job.
  fs.appendFileSync(source, "# changed\n");
  await step("changed source: CLI fails closed, Studio shows no job", async () => {
    const r = cli(wsArgs("status", "greet", "--json"));
    assert.equal(r.code, 1);
    assert.match(r.err, /source changed/);
    assert.equal((await loadText(r.out)).status, INVALID);
  });
}

main().then(() => {
  console.log(results.join("\n"));
  console.log("Studio live CLI consumer checks passed (" + results.filter(r => r.startsWith("PASS")).length + " passed)");
  fs.rmSync(ws, {recursive: true, force: true});
}, (error) => {
  console.log(results.join("\n"));
  console.error("FAIL", error.message);
  console.error("workspace kept at " + ws);
  process.exit(1);
});
