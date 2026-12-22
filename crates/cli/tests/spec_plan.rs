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

fn call(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn shared_app_spec_validates_and_plans_without_approval_or_execution() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let workspace = root.join("workspace");
    init_workspace(&workspace).unwrap();
    let input = root.join("input.py");
    fs::write(&input, include_bytes!("../../../verification/greeting.py")).unwrap();
    let store = JobStore::import(&workspace, "demo", &input).unwrap();
    let path = root.join("spec.json");
    let example = include_bytes!("../../../schemas/app-spec.json");
    fs::write(&path, example).unwrap();
    let args = ["spec-plan", "demo", "spec.json", "--workspace", "workspace"];
    assert!(!call(root, &args).status.success());
    let writer = store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let output = workspace.join("artifacts/job-demo");
    fs::create_dir(&output).unwrap();
    fs::write(
        output.join("analysis.json"),
        include_bytes!("../../../schemas/analysis.json"),
    )
    .unwrap();
    writer.complete(JobAction::Analyze, b"analysis").unwrap();
    drop(writer);
    let prior = store.events().unwrap();
    let validation = call(
        root,
        &["validate", "spec.json", "--kind", "app-spec", "--json"],
    );
    assert!(validation.status.success());
    let plan = call(root, &args);
    assert!(plan.status.success(), "{plan:?}");
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(plan["job_id"], "demo");
    assert_eq!(plan["revision"], 3);
    assert_eq!(plan["spec_sha256"], sha256(example));
    assert_eq!(plan["authority"], "none");
    assert_eq!(plan["modules"][0]["behavior_ids"], json!(["greet"]));
    assert_eq!(plan["unresolved_count"], 1);
    assert_eq!(plan["test_count"], 1);
    assert_eq!(store.events().unwrap(), prior);
    assert!(!output.join("draft").exists());
}
#[test]
fn proposed_spec_rejects_unassigned_behavior_and_mismatched_source_evidence() {
    let spec: Value =
        serde_json::from_slice(include_bytes!("../../../schemas/app-spec.json")).unwrap();
    let mut changed = spec.clone();
    changed["modules"][0]["behavior_ids"] = json!(["different"]);
    assert!(
        soulforge_core::contracts::AppSpec::from_json(&serde_json::to_vec(&changed).unwrap())
            .is_err()
    );
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let workspace = root.join("workspace");
    init_workspace(&workspace).unwrap();
    let source = root.join("input.py");
    fs::write(&source, include_bytes!("../../../verification/greeting.py")).unwrap();
    let store = JobStore::import(&workspace, "demo", &source).unwrap();
    let writer = store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let output = workspace.join("artifacts/job-demo");
    fs::create_dir(&output).unwrap();
    fs::write(
        output.join("analysis.json"),
        include_bytes!("../../../schemas/analysis.json"),
    )
    .unwrap();
    writer.complete(JobAction::Analyze, b"analysis").unwrap();
    drop(writer);
    let prior = store.events().unwrap();
    let path = root.join("spec.json");
    let args = ["spec-plan", "demo", "spec.json", "--workspace", "workspace"];
    let mut other = spec.clone();
    other["source_sha256"] = json!("0".repeat(64));
    fs::write(&path, serde_json::to_vec(&other).unwrap()).unwrap();
    assert!(!call(root, &args).status.success());
    let mut line = spec;
    line["behaviors"][0]["evidence_lines"] = json!([800]);
    fs::write(&path, serde_json::to_vec(&line).unwrap()).unwrap();
    assert!(!call(root, &args).status.success());
    assert_eq!(prior, store.events().unwrap());
    assert!(!output.join("draft").exists());
}
