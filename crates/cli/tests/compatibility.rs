use serde_json::{Value, json};
use std::{fs, process::Command};

#[test]
fn supplied_json_observations_compare_order_independently_without_running_apps() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let observe = |stdout: &str| json!({"invocation_sha256":"a".repeat(64),"exit_code":0,"stdout":stdout,"stderr":"","files":[{"path":"output/result.json","sha256":"b".repeat(64)}]});
    let e = json!({"version":"1","case_id":"ordinary_case","stdout_format":"json_value","expected":observe("{\"answer\":42,\"labels\":[\"a\",\"b\"]}"),"candidate":observe("{ \"labels\":[\"a\",\"b\"],\"answer\":42 }")});
    fs::write(root.join("evidence.json"), serde_json::to_vec(&e).unwrap()).unwrap();
    let call = || {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(root)
            .env("PATH", "")
            .args(["compare-observations", "evidence.json"])
            .output()
            .unwrap()
    };
    let out = call();
    assert!(out.status.success(), "{out:?}");
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["matches"], true);
    assert_eq!(result["authority"], "none");
    assert_eq!(fs::read_dir(root).unwrap().count(), 1);
    let mut mismatch = e;
    mismatch["candidate"]["stdout"] = json!("{\"answer\":43,\"labels\":[\"a\",\"b\"]}");
    mismatch["candidate"]["exit_code"] = json!(1);
    mismatch["candidate"]["stderr"] = json!("ordinary diagnostic");
    mismatch["candidate"]["files"][0]["sha256"] = json!("c".repeat(64));
    fs::write(
        root.join("evidence.json"),
        serde_json::to_vec(&mismatch).unwrap(),
    )
    .unwrap();
    let out = call();
    assert_eq!(out.status.code(), Some(1));
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        result["differences"],
        json!(["exit_code", "stdout", "stderr", "file_digest"])
    );
}
#[test]
fn exact_utf8_preserves_newline_and_file_set_differences() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let observation = json!({"invocation_sha256":"a".repeat(64),"exit_code":0,"stdout":"line\n","stderr":"","files":[{"path":"result.csv","sha256":"b".repeat(64)}]});
    let mut candidate = observation.clone();
    candidate["stdout"] = json!("line");
    candidate["files"] = json!([]);
    let e = json!({"version":"1","case_id":"text_case","stdout_format":"utf8_exact","expected":observation,"candidate":candidate});
    fs::write(root.join("evidence.json"), serde_json::to_vec(&e).unwrap()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args(["compare-observations", "evidence.json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["differences"], json!(["stdout", "file_set"]));
}
