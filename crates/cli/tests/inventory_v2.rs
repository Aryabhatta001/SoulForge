use serde_json::{Value, json};
use soulforge_core::{
    init_workspace,
    project::{JobAction, sha256},
    store::JobStore,
};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

fn invoke(root: &Path, operation: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args([operation, "demo", "--workspace", "workspace"])
        .output()
        .unwrap()
}

fn greeting_report() -> Value {
    json!({
        "version": "2", "job_id": "demo",
        "sha256": sha256(include_bytes!("../../../verification/greeting.py")),
        "analyzer_python_version": "3.13.14",
        "symbols": [{"id":0,"kind":"FunctionDef","name":"greet","qualified_name":"greet","parent_id":null,"line":1}],
        "entry_points": [{"kind":"main_guard","api":"__name__ == \"__main__\"","line":5}],
        "cli_arguments": [], "imports": [], "dynamic_imports": [],
        "side_effects": [], "unknowns": []
    })
}

fn setup(root: &Path) -> JobStore {
    let workspace = root.join("workspace");
    init_workspace(&workspace).unwrap();
    let source = root.join("input.py");
    fs::write(&source, include_bytes!("../../../verification/greeting.py")).unwrap();
    JobStore::import(&workspace, "demo", &source).unwrap()
}

fn complete_analysis(root: &Path, store: &JobStore) {
    let writer = store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let output = root.join("workspace/artifacts/job-demo");
    fs::create_dir(&output).unwrap();
    fs::write(
        output.join("analysis.json"),
        include_bytes!("../../../schemas/analysis.json"),
    )
    .unwrap();
    writer.complete(JobAction::Analyze, b"analysis").unwrap();
}

fn put(root: &Path, value: &Value) -> Vec<u8> {
    let bytes = serde_json::to_vec(value).unwrap();
    fs::write(
        root.join("workspace/artifacts/job-demo/inventory.json"),
        &bytes,
    )
    .unwrap();
    bytes
}

#[test]
fn distinct_draft_inspection_never_changes_v1_ir_or_journal() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let store = setup(root);
    assert!(!invoke(root, "inspect-inventory-v2").status.success());
    complete_analysis(root, &store);
    assert!(!invoke(root, "inspect-inventory-v2").status.success());
    let report = greeting_report();
    let bytes = put(root, &report);
    let before = store.project().unwrap();
    let events = store.events().unwrap();
    let ir_before = invoke(root, "ir").stdout;
    let result = invoke(root, "inspect-inventory-v2");
    assert!(result.status.success(), "{result:?}");
    let view: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(view["kind"], "inventory_v2_inspection");
    assert_eq!(view["authority"], "none");
    assert_eq!(view["revision"], 3);
    assert_eq!(view["inventory_sha256"], sha256(&bytes));
    assert_eq!(view["inventory"], report);
    assert_eq!(before, store.project().unwrap());
    assert_eq!(events, store.events().unwrap());
    assert_eq!(ir_before, invoke(root, "ir").stdout);
    let lock = store.writer().unwrap();
    assert!(!invoke(root, "inspect-inventory-v2").status.success());
    drop(lock);
}

#[test]
fn requires_distinct_schema_and_exact_identity_and_explicit_nullable_fields() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let store = setup(root);
    complete_analysis(root, &store);
    let before = store.events().unwrap();
    let report = greeting_report();
    let mut invalid = Vec::new();
    for (field, value) in [
        ("version", json!("1")),
        ("job_id", json!("other")),
        ("sha256", json!("0".repeat(64))),
        ("analyzer_python_version", json!("unverified")),
        ("job", json!({})),
        ("language", json!("python")),
    ] {
        let mut changed = report.clone();
        changed[field] = value;
        invalid.push(changed);
    }
    let mut missing = report.clone();
    missing["symbols"][0]
        .as_object_mut()
        .unwrap()
        .remove("parent_id");
    invalid.push(missing);
    let mut mixed = report.clone();
    mixed["symbols"][0]["unknown"] = json!("unsupported");
    invalid.push(mixed);
    let mut changed = report.clone();
    changed["symbols"][0]["id"] = json!(1);
    invalid.push(changed);
    for line in [0, 10_000] {
        let mut changed = report.clone();
        changed["entry_points"][0]["line"] = json!(line);
        invalid.push(changed);
    }
    let mut changed = report.clone();
    changed["symbols"][0]["parent_id"] = json!(0);
    invalid.push(changed);
    let mut changed = report.clone();
    changed["side_effects"] = json!([{"category":"unknown","api":"x","line":1}]);
    invalid.push(changed);
    let mut changed = report.clone();
    changed["cli_arguments"] =
        json!([{"flags":[],"type":null,"default":{},"required":null,"help":null,"line":1}]);
    invalid.push(changed);
    let mut changed = report.clone();
    changed["cli_arguments"] =
        json!([{"flags":[],"type":null,"default":null,"required":null,"line":1}]);
    invalid.push(changed);
    for case in invalid {
        put(root, &case);
        let result = invoke(root, "inspect-inventory-v2");
        assert!(!result.status.success(), "{case}");
        assert!(result.stdout.is_empty());
    }
    let path = root.join("workspace/artifacts/job-demo/inventory.json");
    fs::write(&path, include_bytes!("../../../schemas/analysis.json")).unwrap();
    assert!(!invoke(root, "inspect-inventory-v2").status.success());
    put(root, &report);
    fs::write(
        root.join("workspace/projects/job-demo/source.py"),
        b"changed\n",
    )
    .unwrap();
    assert!(!invoke(root, "inspect-inventory-v2").status.success());
    assert_eq!(before, store.events().unwrap());
}
