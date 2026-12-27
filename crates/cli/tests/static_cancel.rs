use serde_json::Value;
use soulforge_core::{init_workspace, project::JobAction, store::JobStore};
use std::{fs, process::Command};
#[test]
fn cli_cancel_request_is_revision_bound_and_non_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    let workspace = tmp.path().join("workspace");
    init_workspace(&workspace).unwrap();
    let input = tmp.path().join("fixture.py");
    fs::write(&input, b"print('not executed')\n").unwrap();
    let store = JobStore::import(&workspace, "demo", &input).unwrap();
    let another = tmp.path().join("another");
    init_workspace(&another).unwrap();
    let other = JobStore::import(&another, "demo", &input).unwrap();
    let writer = store.writer().unwrap();
    writer.start_worker_action(JobAction::Analyze).unwrap();
    let ticket = writer.prepare_static_cancel().unwrap();
    let other_writer = other.writer().unwrap();
    other_writer
        .start_worker_action(JobAction::Analyze)
        .unwrap();
    let other_ticket = other_writer.prepare_static_cancel().unwrap();
    let events = store.events().unwrap();
    let run = |sub: &str, root: &std::path::Path, args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .args([sub, "demo", "--workspace"])
            .arg(root)
            .args(args)
            .output()
            .unwrap()
    };
    let output = run("static-cancel-plan", &workspace, &[]);
    assert!(output.status.success(), "{output:?}");
    let plan: Value = serde_json::from_slice(&output.stdout).unwrap();
    let digest = plan["approval_sha256"].as_str().unwrap();
    assert_eq!(plan["authority"], "request_only");
    assert_eq!(plan["supervisor_ready_observed"], true);
    assert_eq!(plan["termination_proven"], false);
    assert!(
        !run("cancel-static", &workspace, &["--request-sha256", digest])
            .status
            .success()
    );
    assert!(
        !run(
            "cancel-static",
            &another,
            &["--approve", "--request-sha256", digest]
        )
        .status
        .success()
    );
    assert!(!other_ticket.requested().unwrap());
    let receipt = run(
        "cancel-static",
        &workspace,
        &["--approve", "--request-sha256", digest],
    );
    assert!(receipt.status.success(), "{receipt:?}");
    let receipt: Value = serde_json::from_slice(&receipt.stdout).unwrap();
    assert_eq!(receipt["request_observed"], true);
    assert_eq!(receipt["supervisor_acknowledged"], false);
    assert_eq!(receipt["termination_proven"], false);
    assert!(ticket.acknowledge_request().unwrap());
    assert_eq!(store.events().unwrap(), events);
    let marker = workspace
        .join("projects/job-demo/.soulforge")
        .join(format!("static-cancel-v1-request-{digest}"));
    fs::write(marker.join("unexpected"), b"x").unwrap();
    assert!(ticket.requested().is_err());
    assert!(!run("static-cancel-plan", &workspace, &[]).status.success());
}

#[cfg(windows)]
#[test]
#[ignore = "explicit native Python 3.13 contained CLI cancellation fixture; no imported source execution"]
fn actual_contained_cli_cancel_preserves_residual_and_recovers_fresh() {
    use std::{
        process::Stdio,
        thread,
        time::{Duration, Instant},
    };
    let python = std::env::var_os("SOULFORGE_WINDOWS_CONTAINED_PYTHON")
        .expect("explicit native Python 3.13 executable");
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let workspace = root.join("workspace");
    init_workspace(&workspace).unwrap();
    let source = root.join("source.py");
    fs::write(&source, b"print('never executed')\n").unwrap();
    let store = JobStore::import(&workspace, "demo", &source).unwrap();
    let exe = root.join("soulforge.exe");
    fs::copy(env!("CARGO_BIN_EXE_soulforge"), &exe).unwrap();
    fs::create_dir(root.join("intelligence")).unwrap();
    fs::write(root.join("intelligence/worker.py"), r#"import sys, subprocess
from pathlib import Path
slot = Path("workspace/artifacts/job-demo")
slot.mkdir()
(slot/"partial").write_bytes(b"retained fixture")
leaf = subprocess.Popen([sys.executable, "-I", "-c", "from pathlib import Path; import time; Path('leaf-ready').write_bytes(b'1'); time.sleep(5); Path('leaf-complete').write_bytes(b'1')"], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
leaf.wait()
"#).unwrap();
    let cli = |args: &[&str]| {
        Command::new(&exe)
            .current_dir(root)
            .args(args)
            .output()
            .unwrap()
    };
    let mut running = Command::new(&exe)
        .current_dir(root)
        .args(["analyze", "demo", "--workspace", "workspace"])
        .env("SOULFORGE_WINDOWS_CONTAINED_STATIC", "1")
        .env("SOULFORGE_WINDOWS_CONTAINED_PYTHON", python)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let ready = root.join("leaf-ready");
    let limit = Instant::now() + Duration::from_secs(15);
    while !ready.is_file() && Instant::now() < limit && running.try_wait().unwrap().is_none() {
        thread::sleep(Duration::from_millis(10));
    }
    assert!(
        ready.is_file(),
        "contained fixture leaf must actually start"
    );
    let before = store.events().unwrap();
    let plan = cli(&["static-cancel-plan", "demo", "--workspace", "workspace"]);
    assert!(plan.status.success(), "{plan:?}");
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    let digest = plan["approval_sha256"].as_str().unwrap();
    let request = cli(&[
        "cancel-static",
        "demo",
        "--workspace",
        "workspace",
        "--approve",
        "--request-sha256",
        digest,
    ]);
    assert!(request.status.success(), "{request:?}");
    let result = running.wait_with_output().unwrap();
    assert!(!result.status.success());
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8_lossy(&result.stderr).contains("worker_static_cancel_requested"));
    assert_eq!(store.events().unwrap(), before);
    let plan = store.static_cancel_plan().unwrap();
    assert!(plan.supervisor_acknowledged && plan.request_observed);
    assert!(plan.direct_child_reaped_observed);
    // A live contained worker spawned a leaf. Kill-on-close is still the
    // fallback: never infer tree quiescence after the job handle closes.
    assert!(!plan.owned_job_empty_observed_before_close);
    assert!(!plan.termination_proven && !plan.lock_observed);
    assert_eq!(
        fs::read(workspace.join("artifacts/job-demo/partial")).unwrap(),
        b"retained fixture"
    );
    let recovery = cli(&[
        "recover-fresh",
        "demo",
        "new",
        "--workspace",
        "workspace",
        "--approve",
        "--revision",
        &plan.revision.to_string(),
        "--source-sha256",
        &plan.source_sha256,
    ]);
    assert!(recovery.status.success(), "{recovery:?}");
    let fresh = JobStore::open(&workspace, "new")
        .unwrap()
        .project()
        .unwrap();
    assert_eq!(fresh.source.sha256, plan.source_sha256);
    assert!(fresh.artifacts.is_empty());
    assert_eq!(store.events().unwrap(), before);
    thread::sleep(Duration::from_millis(5300));
    assert!(
        !root.join("leaf-complete").exists(),
        "inert leaf survived cancellation"
    );
}
