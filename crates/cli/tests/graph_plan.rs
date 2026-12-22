use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn graph_plan_orders_dependencies_and_flags_missing_exact_lock_without_installing() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let bytes = include_bytes!("../../../schemas/module-graph.json");
    fs::write(root.join("graph.json"), bytes).unwrap();
    let out = cli(root, &["graph-plan", "graph.json"]);
    assert!(out.status.success(), "{out:?}");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["dependency_order"], json!(["greetings", "main"]));
    assert_eq!(report["matched_allowlist"][0]["name"], "fixture_dep");
    assert_eq!(
        report["unmatched_dependencies"][0]["name"],
        "unreviewed_dep"
    );
    assert_eq!(report["unresolved_imports"], json!(["dynamic_feature"]));
    assert_eq!(report["authority"], "none");
    assert!(!root.join("main.py").exists());
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
}
#[test]
fn cyclic_graph_and_version_mismatch_remain_explicit_planning_limits() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut graph: Value =
        serde_json::from_slice(include_bytes!("../../../schemas/module-graph.json")).unwrap();
    graph["modules"][1]["imports"] = json!(["main"]);
    graph["allowlist"][0]["version"] = json!("1.2.4");
    fs::write(root.join("graph.json"), serde_json::to_vec(&graph).unwrap()).unwrap();
    let out = cli(root, &["graph-plan", "graph.json"]);
    assert!(out.status.success(), "{out:?}");
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(report["dependency_order"].is_null());
    assert_eq!(
        report["unmatched_dependencies"].as_array().unwrap().len(),
        2
    );
    assert!(
        report["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("cyclic_module_graph"))
    );
    let out = cli(root, &["adapter-registry"]);
    assert!(out.status.success());
    let adapters: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(adapters["version"], "1");
    let adapters = adapters["adapters"].as_array().unwrap();
    assert_eq!(
        adapters
            .iter()
            .filter(|a| a["status"] == "narrow_preview")
            .count(),
        1
    );
    assert!(
        adapters
            .iter()
            .any(|a| a["id"] == "hardware" && a["status"] == "unsupported")
    );
}
