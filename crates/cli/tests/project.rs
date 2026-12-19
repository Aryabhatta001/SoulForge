use serde_json::Value;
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
