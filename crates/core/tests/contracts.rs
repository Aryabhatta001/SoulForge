use serde_json::{Value, json};
use soulforge_core::contracts::{
    BehaviorContract, ContractDiagnosticCode, JobManifest, MAX_CONTRACT_BYTES, MAX_MANIFEST_BYTES,
};
use std::path::Path;

const JOB: &[u8] = include_bytes!("../../../schemas/example.json");
const BEHAVIOR: &[u8] = include_bytes!("../../../schemas/contract.json");

#[test]
fn shared_job_cases_match_the_rust_contract() {
    let cases: Vec<Value> = serde_json::from_slice(include_bytes!(
        "../../../verification/fixtures/job-manifests.json"
    ))
    .unwrap();
    for case in cases {
        let bytes = serde_json::to_vec(&case["manifest"]).unwrap();
        let result = JobManifest::from_json(&bytes);
        assert_eq!(
            result.is_ok(),
            case["accepted"].as_bool().unwrap(),
            "{case}"
        );
        if let Ok(job) = result {
            assert_eq!(serde_json::to_value(job).unwrap(), case["manifest"]);
        }
    }
}

#[test]
fn constructed_job_matches_the_shared_schema_constants() {
    let job = JobManifest::new("demo").unwrap();
    assert_eq!(job.id(), "demo");
    assert_eq!(job, JobManifest::from_json(JOB).unwrap());
    let value = serde_json::to_value(job).unwrap();
    let schema: Value =
        serde_json::from_slice(include_bytes!("../../../schemas/job.schema.json")).unwrap();
    for (name, rule) in schema["properties"].as_object().unwrap() {
        if let Some(expected) = rule.get("const") {
            assert_eq!(&value[name], expected, "{name}");
        }
    }
}

#[test]
fn typed_jobs_reject_duplicate_keys_and_invalid_encoding() {
    let duplicate = String::from_utf8(JOB.to_vec())
        .unwrap()
        .replacen('{', "{\"id\":\"other\",", 1);
    assert!(JobManifest::from_json(duplicate.as_bytes()).is_err());
    assert!(JobManifest::from_json(b"\xff").is_err());
    assert!(JobManifest::from_json(b"{}").is_err());
    assert!(JobManifest::from_json(b"{} {}").is_err());
    assert!(JobManifest::new("../escape").is_err());
}

#[test]
fn behavior_round_trip_preserves_the_greeting_contract() {
    let contract = BehaviorContract::from_json(BEHAVIOR).unwrap();
    assert_eq!(contract.expected_stdout(), "Hello, SoulForge!\n");
    assert_eq!(contract.evidence()[0].line(), 6);
    assert_eq!(contract.evidence()[0].stdout(), contract.expected_stdout());
    assert_eq!(contract.source_sha256().len(), 64);
    assert_eq!(contract.rust_sha256().len(), 64);
    let value = serde_json::to_value(&contract).unwrap();
    assert_eq!(value, serde_json::from_slice::<Value>(BEHAVIOR).unwrap());
    assert_eq!(
        BehaviorContract::from_json(&serde_json::to_vec(&contract).unwrap()).unwrap(),
        contract
    );
}

#[test]
fn behavior_rejects_unverifiable_or_unsupported_claims() {
    for (name, value) in [
        ("version", json!("2")),
        ("target", json!("windows")),
        ("exit_code", json!(1)),
        ("exit_code", json!(true)),
        ("exit_code", json!(0.5)),
        ("stderr", json!("unexpected")),
        ("stdout", json!("changed")),
        ("source_sha256", json!("g".repeat(64))),
        ("source_sha256", json!("A".repeat(64))),
        ("rust_sha256", json!("0".repeat(63))),
        ("rust_sha256", json!(format!("{}\n", "0".repeat(64)))),
        ("evidence", json!([])),
        (
            "evidence",
            json!([{"line": 0, "stdout": "Hello, SoulForge!\n"}]),
        ),
        (
            "evidence",
            json!([{"line": -1, "stdout": "Hello, SoulForge!\n"}]),
        ),
        (
            "evidence",
            json!([{"line": 4294967296_u64, "stdout": "Hello, SoulForge!\n"}]),
        ),
        ("evidence", json!([{"line": 6, "stdout": "different"}])),
        (
            "evidence",
            json!([{"line": 6, "stdout": "Hello, SoulForge!\n", "extra": 1}]),
        ),
        ("extra", json!(true)),
    ] {
        let mut data: Value = serde_json::from_slice(BEHAVIOR).unwrap();
        data[name] = value;
        assert!(
            BehaviorContract::from_json(&serde_json::to_vec(&data).unwrap()).is_err(),
            "accepted {name}: {data}"
        );
    }
}

#[test]
fn behavior_checks_combined_evidence_and_required_fields() {
    let mut data: Value = serde_json::from_slice(BEHAVIOR).unwrap();
    data["evidence"] = json!([
        {"line": 1, "stdout": "Hello, "},
        {"line": 2, "stdout": "SoulForge!\n"}
    ]);
    assert!(BehaviorContract::from_json(&serde_json::to_vec(&data).unwrap()).is_ok());
    for name in [
        "version",
        "target",
        "stdout",
        "stderr",
        "exit_code",
        "evidence",
        "source_sha256",
        "rust_sha256",
    ] {
        let mut missing = data.clone();
        missing.as_object_mut().unwrap().remove(name);
        assert!(
            BehaviorContract::from_json(&serde_json::to_vec(&missing).unwrap()).is_err(),
            "{name}"
        );
    }
    let duplicate =
        String::from_utf8(BEHAVIOR.to_vec())
            .unwrap()
            .replacen('{', "{\"version\":\"1\",", 1);
    assert!(BehaviorContract::from_json(duplicate.as_bytes()).is_err());
    let nested_duplicate = String::from_utf8(BEHAVIOR.to_vec())
        .unwrap()
        .replace("\"line\": 6", "\"line\": 1, \"line\": 6");
    assert!(BehaviorContract::from_json(nested_duplicate.as_bytes()).is_err());
}

#[test]
fn contract_sizes_are_bounded_and_directories_are_rejected() {
    let mut job = JOB.to_vec();
    job.resize(MAX_MANIFEST_BYTES, b' ');
    assert!(JobManifest::from_json(&job).is_ok());
    job.push(b' ');
    assert!(JobManifest::from_json(&job).is_err());
    let mut behavior = BEHAVIOR.to_vec();
    behavior.resize(MAX_CONTRACT_BYTES, b' ');
    assert!(BehaviorContract::from_json(&behavior).is_ok());
    behavior.push(b' ');
    assert!(BehaviorContract::from_json(&behavior).is_err());
    assert!(JobManifest::read(Path::new(env!("CARGO_MANIFEST_DIR"))).is_err());
}

#[test]
fn file_reads_enforce_the_same_byte_limits() {
    let path = std::env::temp_dir().join(format!(
        "soulforge-large-manifest-{}.json",
        std::process::id()
    ));
    let mut bytes = JOB.to_vec();
    bytes.resize(MAX_MANIFEST_BYTES + 1, b' ');
    std::fs::write(&path, bytes).unwrap();
    let result = JobManifest::read(&path);
    std::fs::remove_file(path).unwrap();
    assert!(result.unwrap_err().to_string().contains("4096"));
}

#[cfg(unix)]
#[test]
fn file_reads_reject_symlinks() {
    let path = std::env::temp_dir().join(format!(
        "soulforge-link-manifest-{}.json",
        std::process::id()
    ));
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../schemas/example.json");
    std::os::unix::fs::symlink(source, &path).unwrap();
    let result = JobManifest::read(&path);
    std::fs::remove_file(path).unwrap();
    assert!(result.unwrap_err().to_string().contains("regular file"));
}

#[test]
fn diagnostics_classify_read_syntax_and_contract_errors() {
    let empty = tempfile::tempdir().unwrap();
    let missing = JobManifest::read(&empty.path().join("missing.json"))
        .unwrap_err()
        .diagnostic();
    assert_eq!(missing.code, ContractDiagnosticCode::ReadFailed);
    assert_eq!((missing.line, missing.column), (None, None));

    let malformed = JobManifest::from_json(b"{\n  ?}").unwrap_err().diagnostic();
    assert_eq!(malformed.code, ContractDiagnosticCode::InvalidJson);
    assert_eq!((malformed.line, malformed.column), (Some(2), Some(3)));

    let bad_shape = JobManifest::from_json(b"{}").unwrap_err().diagnostic();
    assert_eq!(bad_shape.code, ContractDiagnosticCode::InvalidContract);
    assert!(bad_shape.message.contains("missing field"));

    let bad_id = JobManifest::new("").unwrap_err().diagnostic();
    assert_eq!(bad_id.code, ContractDiagnosticCode::InvalidContract);
    assert_eq!((bad_id.line, bad_id.column), (None, None));
}
