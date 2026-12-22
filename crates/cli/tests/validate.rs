use serde_json::{Value, json};
use std::{path::Path, process::Command};

fn validate(relative: &str, extra: &[&str]) -> std::process::Output {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
    validate_path(&path, extra)
}

fn validate_path(path: &Path, extra: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .env("PATH", "")
        .arg("validate")
        .arg(path)
        .args(extra)
        .output()
        .unwrap()
}

#[test]
fn validates_job_without_python_on_path() {
    let result = validate("schemas/example.json", &[]);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        String::from_utf8(result.stdout).unwrap().trim(),
        "Valid job demo"
    );
    assert!(result.stderr.is_empty());
}

#[test]
fn rejects_manifest_path_escape_without_python() {
    let result = validate("schemas/invalid.json", &[]);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("input"));
}

#[test]
fn validates_behavior_with_an_explicit_kind() {
    let result = validate("schemas/contract.json", &["--kind", "behavior"]);
    assert!(result.status.success(), "{result:?}");
    assert!(String::from_utf8_lossy(&result.stdout).contains("1 evidence entries"));
    assert!(result.stderr.is_empty());
    let wrong_kind = validate("schemas/contract.json", &[]);
    assert_eq!(wrong_kind.status.code(), Some(1));
    let missing = validate("schemas/missing-contract.json", &[]);
    assert_eq!(missing.status.code(), Some(1));
}

fn json_report(result: &std::process::Output, exit_code: i32) -> Value {
    assert_eq!(result.status.code(), Some(exit_code), "{result:?}");
    assert!(result.stderr.is_empty(), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn json_validation_reports_success_for_both_contract_kinds() {
    let job = validate("schemas/example.json", &["--json"]);
    assert_eq!(
        json_report(&job, 0),
        json!({"version": "1", "kind": "job", "valid": true, "diagnostics": []})
    );
    let behavior = validate("schemas/contract.json", &["--kind", "behavior", "--json"]);
    assert_eq!(
        json_report(&behavior, 0),
        json!({"version": "1", "kind": "behavior", "valid": true, "diagnostics": []})
    );
}

#[test]
fn json_validation_reports_an_invalid_contract_without_changing_exit_status() {
    let result = validate("schemas/contract.json", &["--json"]);
    let report = json_report(&result, 1);
    assert_eq!(report["version"], "1");
    assert_eq!(report["kind"], "job");
    assert_eq!(report["valid"], false);
    assert_eq!(report["diagnostics"].as_array().unwrap().len(), 1);
    assert_eq!(report["diagnostics"][0]["code"], "invalid_contract");
    assert!(
        !report["diagnostics"][0]["message"]
            .as_str()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn json_validation_distinguishes_unreadable_file_and_malformed_json() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("missing.json");
    let report = json_report(&validate_path(&missing, &["--json"]), 1);
    let error = &report["diagnostics"][0];
    assert_eq!(error["code"], "read_failed");
    assert!(error.get("line").is_none());
    assert!(error.get("column").is_none());

    let malformed = dir.path().join("malformed.json");
    std::fs::write(&malformed, "{\n  ?}").unwrap();
    let report = json_report(
        &validate_path(&malformed, &["--kind", "behavior", "--json"]),
        1,
    );
    assert_eq!(report["kind"], "behavior");
    assert_eq!(report["valid"], false);
    let error = &report["diagnostics"][0];
    assert_eq!(error["code"], "invalid_json");
    assert_eq!(error["line"], 2);
    assert_eq!(error["column"], 3);
}

#[test]
fn draft_worker_outcome_validates_without_python_or_executing_any_worker() {
    let human = validate("schemas/worker-outcome.json", &["--kind", "worker-outcome"]);
    assert!(human.status.success(), "{human:?}");
    assert_eq!(
        String::from_utf8(human.stdout).unwrap().trim(),
        "Valid draft worker outcome"
    );
    assert!(human.stderr.is_empty());

    let machine = validate(
        "schemas/worker-outcome.json",
        &["--kind", "worker-outcome", "--json"],
    );
    assert_eq!(
        json_report(&machine, 0),
        json!({"version":"1","kind":"worker-outcome","valid":true,"diagnostics":[]})
    );
    let wrong_kind = validate(
        "schemas/example.json",
        &["--kind", "worker-outcome", "--json"],
    );
    let report = json_report(&wrong_kind, 1);
    assert_eq!(report["valid"], false);
    assert_eq!(report["diagnostics"][0]["code"], "invalid_contract");
}

#[test]
fn worker_outcome_cli_accepts_integral_decimal_and_exponent_line_spellings() {
    let sandbox = tempfile::tempdir().unwrap();
    let fixture = include_str!("../../../schemas/worker-outcome.json");
    for (index, token) in ["1.0", "1e0"].into_iter().enumerate() {
        let path = sandbox.path().join(format!("line-{index}.json"));
        std::fs::write(
            &path,
            fixture.replacen("\"line\": 1", &format!("\"line\": {token}"), 1),
        )
        .unwrap();
        let result = validate_path(&path, &["--kind", "worker-outcome", "--json"]);
        assert_eq!(
            json_report(&result, 0),
            json!({"version":"1","kind":"worker-outcome","valid":true,"diagnostics":[]})
        );
    }
}
