use std::{path::Path, process::Command};

fn validate(relative: &str, extra: &[&str]) -> std::process::Output {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative);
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
