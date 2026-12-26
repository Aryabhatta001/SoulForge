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
    let lineage_path = workspace.join("projects/job-fresh/.soulforge/fresh-recovery-v1.json");
    let lineage_bytes = fs::read(&lineage_path).unwrap();
    let status = lineage_status(root);
    assert_eq!(status["kind"], "fresh_recovery_status");
    assert_eq!(status["authority"], "none");
    assert_eq!(status["previous_reason"], "unfinished_action");
    assert_eq!(status["previous_revision"], 2);
    assert_eq!(status["new_current_revision"], 1);
    assert_eq!(status["source_sha256"], digest);
    assert_eq!(status["previous_process_state"], "unproven");
    assert_eq!(status["execution_started_by_recovery"], false);
    assert_eq!(
        status["lineage_sha256"],
        soulforge_core::project::sha256(&lineage_bytes)
    );
    assert_eq!(fs::read(lineage_path).unwrap(), lineage_bytes);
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
    let status = lineage_status(root);
    assert_eq!(status["previous_reason"], "recorded_failure");
    assert_eq!(status["previous_revision"], 3);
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

fn lineage_status(root: &Path) -> Value {
    let result = cli(root, &["fresh-recovery-status", "fresh"]);
    assert!(result.status.success(), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn fail_lineage_status(root: &Path) {
    let result = cli(root, &["fresh-recovery-status", "fresh"]);
    assert!(!result.status.success(), "{result:?}");
    assert!(result.stdout.is_empty());
}

fn failed_recovery_fixture(root: &Path) -> (JobStore, JobStore) {
    let workspace = root.join("workspace");
    fs::write(
        root.join("input.py"),
        b"raise RuntimeError('not executed')\n",
    )
    .unwrap();
    assert!(cli(root, &["init"]).status.success());
    assert!(cli(root, &["import", "demo", "input.py"]).status.success());
    let old = JobStore::open(&workspace, "demo").unwrap();
    let writer = old.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    writer
        .fail(JobAction::Analyze, "synthetic failure")
        .unwrap();
    drop(writer);
    let digest = old.project().unwrap().source.sha256;
    let recover = cli(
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
    );
    assert!(recover.status.success(), "{recover:?}");
    let new = JobStore::open(&workspace, "fresh").unwrap();
    (old, new)
}

#[test]
fn fresh_recovery_lineage_survives_later_commits_without_claiming_termination() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    let (old, new) = failed_recovery_fixture(root);
    let first = lineage_status(root);
    let old_writer = old.writer().unwrap();
    old_writer.start(JobAction::Analyze).unwrap();
    old_writer
        .fail(JobAction::Analyze, "second synthetic failure")
        .unwrap();
    drop(old_writer);
    let new_writer = new.writer().unwrap();
    new_writer.start(JobAction::Analyze).unwrap();
    let lock = root.join("workspace/projects/job-fresh/.soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();
    let report = lineage_status(root);
    assert_eq!(report["previous_revision"], 3);
    assert_eq!(report["previous_current_revision"], 5);
    assert_eq!(report["new_revision"], 1);
    assert_eq!(report["new_current_revision"], 2);
    assert_eq!(
        report["previous_history_sha256"],
        first["previous_history_sha256"]
    );
    assert_eq!(
        report["new_import_event_sha256"],
        first["new_import_event_sha256"]
    );
    assert_eq!(report["lineage_sha256"], first["lineage_sha256"]);
    assert_eq!(report["authority"], "none");
    assert_eq!(report["previous_process_state"], "unproven");
    assert_eq!(fs::read(lock).unwrap(), lock_bytes);
    assert_eq!(old.events().unwrap().len(), 5);
    assert_eq!(new.events().unwrap().len(), 2);
    drop(new_writer);
}

#[test]
fn fresh_recovery_lineage_rejects_changed_records_and_input() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    failed_recovery_fixture(root);
    let original_status = lineage_status(root);
    for relative in [
        "workspace/projects/job-demo/.soulforge/events/00000003.json",
        "workspace/projects/job-fresh/.soulforge/events/00000001.json",
    ] {
        let path = root.join(relative);
        let original = fs::read(&path).unwrap();
        let mut changed: Value = serde_json::from_slice(&original).unwrap();
        let t = changed["timestamp_ms"].as_u64().unwrap();
        changed["timestamp_ms"] = json!(t + 1);
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        fail_lineage_status(root);
        fs::write(&path, original).unwrap();
        assert_eq!(lineage_status(root), original_status);
    }
    for relative in [
        "workspace/projects/job-demo/source.py",
        "workspace/projects/job-fresh/source.py",
    ] {
        let path = root.join(relative);
        let original = fs::read(&path).unwrap();
        fs::write(&path, b"changed").unwrap();
        fail_lineage_status(root);
        fs::write(&path, original).unwrap();
        assert_eq!(lineage_status(root), original_status);
    }
}

#[test]
fn fresh_recovery_lineage_denies_malformed_missing_or_overclaimed_receipts() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    failed_recovery_fixture(root);
    let status = lineage_status(root);
    let path = root.join("workspace/projects/job-fresh/.soulforge/fresh-recovery-v1.json");
    let original = fs::read(&path).unwrap();
    for (key, value) in [
        ("authority", json!("execution")),
        ("previous_process_state", json!("terminated")),
        ("execution_started", json!(true)),
        ("previous_revision", json!(999999)),
        ("new_revision", json!(2)),
        ("new_job_id", json!("other")),
        ("previous_job_id", json!("../bad")),
        ("previous_reason", json!("residual_output_observed")),
        ("previous_history_sha256", json!("0".repeat(64))),
        ("new_import_event_sha256", json!("0".repeat(64))),
        ("source_sha256", json!("0".repeat(64))),
        ("unknown_field", json!(true)),
    ] {
        let mut changed: Value = serde_json::from_slice(&original).unwrap();
        changed[key] = value;
        fs::write(&path, serde_json::to_vec(&changed).unwrap()).unwrap();
        fail_lineage_status(root);
    }
    for bytes in [b"{".to_vec(), vec![b' '; 4097]] {
        fs::write(&path, bytes).unwrap();
        fail_lineage_status(root);
    }
    // Simulate an absent receipt in a disposable fixture only.
    fs::remove_file(&path).unwrap();
    fail_lineage_status(root);
    fs::write(&path, original).unwrap();
    assert_eq!(lineage_status(root), status);
    let ordinary = cli(root, &["fresh-recovery-status", "demo"]);
    assert!(!ordinary.status.success());
    assert!(ordinary.stdout.is_empty());
}

#[test]
fn fresh_recovery_lineage_marks_residual_presence_as_historical() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    let workspace = root.join("workspace");
    fs::write(root.join("input.py"), b"print('not executed')\n").unwrap();
    assert!(cli(root, &["init"]).status.success());
    assert!(cli(root, &["import", "demo", "input.py"]).status.success());
    let old = JobStore::open(&workspace, "demo").unwrap();
    let residual = workspace.join("artifacts/job-demo");
    fs::create_dir(&residual).unwrap();
    let marker = residual.join("partial");
    fs::write(&marker, b"uncommitted bytes").unwrap();
    let digest = old.project().unwrap().source.sha256;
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
    assert!(result.status.success(), "{result:?}");
    let status = lineage_status(root);
    assert_eq!(status["previous_reason"], "residual_output_observed");
    assert_eq!(status["previous_process_state"], "unproven");
    assert_eq!(fs::read(&marker).unwrap(), b"uncommitted bytes");
    // Only this disposable test changes its own residual bytes. Inspection
    // is a historical lineage check, not a residual content proof.
    fs::write(&marker, b"still uncommitted").unwrap();
    assert_eq!(lineage_status(root), status);
    assert_eq!(old.events().unwrap().len(), 1);
}

#[test]
fn complete_cli_help_and_version_are_available_on_debug_windows_stack() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path();
    let help = cli(root, &["--help"]);
    assert!(help.status.success(), "{help:?}");
    assert!(String::from_utf8_lossy(&help.stdout).contains("fresh-recovery-status"));
    let version = cli(root, &["--version"]);
    assert!(version.status.success(), "{version:?}");
    let subcommand = cli(root, &["fresh-recovery-status", "--help"]);
    assert!(subcommand.status.success(), "{subcommand:?}");
    assert!(!root.join("workspace").exists());
}
