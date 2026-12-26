use serde_json::{Value, json};
use soulforge_core::{project::JobAction, store::JobStore};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn cli(root: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn native_import_status_and_events_work_without_python_or_source_execution() {
    let folder = tempfile::tempdir().unwrap();
    let source = b"raise RuntimeError('must never execute on the host')\n";
    fs::write(folder.path().join("input.py"), source).unwrap();
    assert!(cli(folder.path(), &["init"]).status.success());
    let imported = cli(folder.path(), &["import", "demo", "input.py"]);
    assert!(imported.status.success(), "{imported:?}");
    let status = cli(folder.path(), &["status", "demo", "--json"]);
    assert!(status.status.success(), "{status:?}");
    let project: Value = serde_json::from_slice(&status.stdout).unwrap();
    assert_eq!(project["state"], "imported");
    assert_eq!(project["revision"], 1);
    assert_eq!(project["source"]["bytes"], source.len());
    let events = cli(folder.path(), &["events", "demo"]);
    let records: Vec<Value> = serde_json::from_slice(&events.stdout).unwrap();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["event"]["type"], "imported");
    assert_eq!(cli(folder.path(), &["ir", "demo"]).status.code(), Some(1));
    let again = cli(folder.path(), &["import", "demo", "input.py"]);
    assert_eq!(again.status.code(), Some(1));
    assert_eq!(
        fs::read(folder.path().join("workspace/projects/job-demo/source.py")).unwrap(),
        source
    );
}

#[test]
fn native_inspection_rejects_modified_input_and_invalid_ids() {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("input.py"), b"print('hello')\n").unwrap();
    assert!(cli(folder.path(), &["init"]).status.success());
    assert!(
        cli(folder.path(), &["import", "demo", "input.py"])
            .status
            .success()
    );
    fs::write(
        folder.path().join("workspace/projects/job-demo/source.py"),
        b"changed",
    )
    .unwrap();
    let status = cli(folder.path(), &["status", "demo"]);
    assert_eq!(status.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&status.stderr).contains("source changed"));
    assert_eq!(
        cli(folder.path(), &["status", "../demo"]).status.code(),
        Some(1)
    );
    // Audit records remain readable after source damage.
    assert!(cli(folder.path(), &["events", "demo"]).status.success());
}

#[test]
fn status_json_failure_is_a_redacted_non_project_diagnostic() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    fs::write(root.join("input.py"), b"print('hello')\n").unwrap();
    assert!(cli(root, &["init"]).status.success());
    assert!(cli(root, &["import", "demo", "input.py"]).status.success());
    let project = root.join("workspace/projects/job-demo");
    let source = project.join("source.py");
    let manifest = project.join("job.json");
    let original = fs::read(&source).unwrap();
    let original_manifest = fs::read(&manifest).unwrap();
    let assert_diagnostic = |id: &str, code: &str| {
        let output = cli(root, &["status", id, "--json"]);
        assert_eq!(output.status.code(), Some(1));
        let value: Value = serde_json::from_slice(&output.stdout).unwrap();
        assert_eq!(value["version"], "1");
        assert_eq!(value["kind"], "status_diagnostic");
        assert_eq!(value["valid"], false);
        assert_eq!(value["diagnostics"][0]["code"], code);
        assert_eq!(value["diagnostics"].as_array().unwrap().len(), 1);
        assert!(value.get("state").is_none());
        assert!(value.get("revision").is_none());
        assert!(!String::from_utf8_lossy(&output.stdout).contains("secret-marker"));
    };
    assert_diagnostic("missing", "required_input_missing");
    assert_diagnostic("../secret-marker", "invalid_job_data");
    fs::write(&source, b"# secret-marker\n").unwrap();
    assert_diagnostic("demo", "source_changed");
    assert_eq!(fs::read(&source).unwrap(), b"# secret-marker\n");
    fs::write(&source, original).unwrap();
    fs::write(&manifest, b"secret-marker").unwrap();
    assert_diagnostic("demo", "invalid_job_data");
    fs::write(&manifest, original_manifest).unwrap();
    let output = cli(root, &["status", "demo", "--json"]);
    assert!(output.status.success());
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["state"], "imported");
    assert_eq!(value["revision"], 1);
    assert!(value.get("diagnostics").is_none());
}

fn recovery_plan(root: &Path) -> Value {
    let result = cli(root, &["recovery-plan", "demo"]);
    assert!(result.status.success(), "{result:?}");
    assert!(result.stderr.is_empty(), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn recovery_plan_is_read_only_and_distinguishes_an_observed_lock() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    fs::write(root.join("input.py"), b"print('not executed')\n").unwrap();
    assert!(cli(root, &["init"]).status.success());
    assert!(cli(root, &["import", "demo", "input.py"]).status.success());
    let clean = recovery_plan(root);
    assert_eq!(clean["version"], "1");
    assert_eq!(clean["revision"], 1);
    assert_eq!(clean["recommendation"], "no_issue_observed");
    assert_eq!(clean["uncommitted_outputs"], json!([]));

    let workspace = root.join("workspace");
    let store = JobStore::open(&workspace, "demo").unwrap();
    let writer = store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let project = workspace.join("projects/job-demo");
    let lock = project.join(".soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();
    let pending = project.join(".soulforge/events/.pending-test");
    fs::write(&pending, b"not a committed event").unwrap();
    let output = workspace.join("artifacts/job-demo");
    fs::create_dir(&output).unwrap();
    let partial = output.join("analysis.json");
    fs::write(&partial, b"partial").unwrap();

    let observed = recovery_plan(root);
    assert_eq!(observed["state"], "imported");
    assert_eq!(observed["revision"], 2);
    assert_eq!(observed["unfinished_action"], "analyze");
    assert_eq!(observed["lock_observed"], true);
    assert!(observed["recorded_failure"].is_null());
    assert_eq!(
        observed["uncommitted_outputs"],
        json!(["analysis_directory"])
    );
    assert_eq!(observed["recommendation"], "review_lock");
    assert_eq!(fs::read(&lock).unwrap(), lock_bytes);

    drop(writer);
    let unlocked = recovery_plan(root);
    assert_eq!(unlocked["lock_observed"], false);
    assert_eq!(unlocked["unfinished_action"], "analyze");
    assert_eq!(unlocked["recommendation"], "use_fresh_job");
    assert_eq!(store.events().unwrap().len(), 2);
    assert_eq!(fs::read(&pending).unwrap(), b"not a committed event");
    assert_eq!(fs::read(&partial).unwrap(), b"partial");
}
