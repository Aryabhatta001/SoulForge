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

#[test]
fn fresh_recovery_copies_only_reviewed_input_and_preserves_failed_job() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    let workspace = root.join("workspace");
    let source = b"raise RuntimeError('must not execute')\n";
    fs::write(root.join("input.py"), source).unwrap();
    assert!(cli(root, &["init"]).status.success());
    assert!(cli(root, &["import", "demo", "input.py"]).status.success());
    let store = JobStore::open(&workspace, "demo").unwrap();
    let digest = store.project().unwrap().source.sha256;
    let writer = store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let partial_dir = workspace.join("artifacts/job-demo");
    fs::create_dir(&partial_dir).unwrap();
    let partial = partial_dir.join("analysis.json");
    fs::write(&partial, b"partial output must survive").unwrap();
    let journal = cli(root, &["events", "demo"]).stdout;
    let recover = |id: &str, revision: &str, sha: &str, approve: bool| {
        let mut args = vec![
            "recover-fresh",
            "demo",
            id,
            "--revision",
            revision,
            "--source-sha256",
            sha,
        ];
        if approve {
            args.push("--approve");
        }
        cli(root, &args)
    };
    assert!(!recover("fresh", "2", &digest, true).status.success());
    assert!(workspace.join("projects/job-demo/.soulforge/lock").exists());
    assert!(!workspace.join("projects/job-fresh").exists());
    drop(writer);
    assert!(!recover("fresh", "2", &digest, false).status.success());
    assert!(!recover("fresh", "1", &digest, true).status.success());
    assert!(
        !recover("fresh", "2", &"0".repeat(64), true)
            .status
            .success()
    );
    assert!(!recover("demo", "2", &digest, true).status.success());
    fs::create_dir(workspace.join("artifacts/job-collision")).unwrap();
    assert!(!recover("collision", "2", &digest, true).status.success());
    let old_source = workspace.join("projects/job-demo/source.py");
    fs::write(&old_source, b"tampered").unwrap();
    assert!(!recover("fresh", "2", &digest, true).status.success());
    fs::write(&old_source, source).unwrap();
    assert!(!workspace.join("projects/job-fresh").exists());
    let result = recover("fresh", "2", &digest, true);
    assert!(result.status.success(), "{result:?}");
    let receipt: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(receipt["kind"], "fresh_recovery");
    assert_eq!(receipt["previous_job_id"], "demo");
    assert_eq!(receipt["previous_revision"], 2);
    assert_eq!(receipt["new_job_id"], "fresh");
    assert_eq!(receipt["new_revision"], 1);
    assert_eq!(receipt["source_sha256"], digest);
    assert_eq!(receipt["previous_process_state"], "unproven");
    assert_eq!(receipt["execution_started"], false);
    let fresh = JobStore::open(&workspace, "fresh").unwrap();
    let project = fresh.project().unwrap();
    assert_eq!(project.source, store.project().unwrap().source);
    assert_eq!(project.revision, 1);
    assert!(project.active_action.is_none());
    assert!(project.artifacts.is_empty());
    assert_eq!(fresh.events().unwrap().len(), 1);
    assert!(!workspace.join("artifacts/job-fresh").exists());
    assert_eq!(fs::read(&old_source).unwrap(), source);
    assert_eq!(
        fs::read(workspace.join("projects/job-fresh/source.py")).unwrap(),
        source
    );
    assert_eq!(cli(root, &["events", "demo"]).stdout, journal);
    assert_eq!(fs::read(&partial).unwrap(), b"partial output must survive");
    assert!(!workspace.join("projects/job-demo/.soulforge/lock").exists());
    assert!(!recover("fresh", "2", &digest, true).status.success());
    assert_eq!(fresh.events().unwrap().len(), 1);
}

#[test]
fn fresh_recovery_requires_a_recovery_issue() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    fs::write(root.join("input.py"), b"print('not executed')\n").unwrap();
    assert!(cli(root, &["init"]).status.success());
    assert!(cli(root, &["import", "demo", "input.py"]).status.success());
    let store = JobStore::open(&root.join("workspace"), "demo").unwrap();
    let digest = store.project().unwrap().source.sha256;
    let result = cli(
        root,
        &[
            "recover-fresh",
            "demo",
            "fresh",
            "--approve",
            "--revision",
            "1",
            "--source-sha256",
            &digest,
        ],
    );
    assert!(!result.status.success());
    assert!(!root.join("workspace/projects/job-fresh").exists());
    assert_eq!(store.events().unwrap().len(), 1);
}

#[test]
fn fresh_recovery_of_recorded_failure_has_single_winner_for_same_destination() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    let workspace = root.join("workspace");
    fs::write(root.join("input.py"), b"print('not executed')\n").unwrap();
    assert!(cli(root, &["init"]).status.success());
    assert!(cli(root, &["import", "demo", "input.py"]).status.success());
    let store = JobStore::open(&workspace, "demo").unwrap();
    let writer = store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    writer
        .fail(JobAction::Analyze, "synthetic worker failure")
        .unwrap();
    drop(writer);
    let digest = store.project().unwrap().source.sha256;
    let journal = cli(root, &["events", "demo"]).stdout;
    let fresh = || {
        cli(
            root,
            &[
                "recover-fresh",
                "demo",
                "fresh",
                "--approve",
                "--revision",
                "3",
                "--source-sha256",
                &digest,
            ],
        )
    };
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(fresh);
        let second = scope.spawn(fresh);
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(results.iter().filter(|r| r.status.success()).count(), 1);
    assert_eq!(cli(root, &["events", "demo"]).stdout, journal);
    assert_eq!(
        JobStore::open(&workspace, "fresh")
            .unwrap()
            .events()
            .unwrap()
            .len(),
        1
    );
    assert!(!workspace.join("projects/job-demo/.soulforge/lock").exists());
}
