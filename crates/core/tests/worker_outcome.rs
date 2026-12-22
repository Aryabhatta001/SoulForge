use serde_json::{Value, json};
use soulforge_core::{
    contracts::{CompletedOutput, MAX_WORKER_OUTCOME_BYTES, WorkerOutcome, WorkerOutcomeResult},
    project::JobAction,
};

const EXAMPLE: &[u8] = include_bytes!("../../../schemas/worker-outcome.json");
const RUN: &str = "102030405060708090a0b0c0d0e0f0a1";
const CANCEL: &str = "abcdef0123456789abcdef0123456789";

fn example() -> Value {
    serde_json::from_slice(EXAMPLE).unwrap()
}

fn parse(value: &Value) -> Result<WorkerOutcome, soulforge_core::contracts::ContractError> {
    WorkerOutcome::from_json(&serde_json::to_vec(value).unwrap())
}

#[test]
fn example_round_trips_and_must_match_the_owned_run() {
    let report = WorkerOutcome::from_json(EXAMPLE).unwrap();
    assert_eq!(report.job_id(), "demo");
    assert_eq!(report.run_id(), RUN);
    assert_eq!(report.action(), JobAction::Draft);
    assert_eq!(serde_json::to_value(&report).unwrap(), example());
    assert!(
        report
            .ensure_identity("demo", RUN, JobAction::Draft)
            .is_ok()
    );
    for (job, run, action) in [
        ("other", RUN, JobAction::Draft),
        ("demo", CANCEL, JobAction::Draft),
        ("demo", RUN, JobAction::Verify),
    ] {
        assert!(report.ensure_identity(job, run, action).is_err());
    }
    assert!(report.ensure_cancellation_request(CANCEL).is_err());
}

#[test]
fn completion_outputs_match_the_action() {
    let mut result = example();
    result["outcome"] = json!({"status":"completed","output":"artifact_candidate"});
    assert_eq!(
        parse(&result).unwrap().outcome(),
        &WorkerOutcomeResult::Completed {
            output: CompletedOutput::ArtifactCandidate
        }
    );
    result["action"] = json!("verify");
    assert!(parse(&result).is_err());
    result["outcome"]["output"] = json!("verification_report");
    assert!(parse(&result).is_ok());
    result["action"] = json!("export");
    assert!(parse(&result).is_err());
}

#[test]
fn cancellation_acknowledges_the_requested_id_without_granting_a_retry() {
    let mut result = example();
    result["outcome"] = json!({
        "status":"cancelled",
        "request_id":CANCEL,
        "acknowledgement":"owned_children_stopped",
        "output":"unknown"
    });
    let report = parse(&result).unwrap();
    assert!(report.ensure_cancellation_request(CANCEL).is_ok());
    assert!(report.ensure_cancellation_request(RUN).is_err());
    result["outcome"]["acknowledgement"] = json!("request_received");
    assert!(parse(&result).is_err());
    result["outcome"]["acknowledgement"] = json!("owned_children_stopped");
    result["outcome"]["retryability"] = json!("after_review");
    assert!(parse(&result).is_err());
}

#[test]
fn invalid_identity_fields_unknown_payloads_and_large_reports_fail() {
    for (name, value) in [
        ("version", json!("2")),
        ("job_id", json!("Demo")),
        ("run_id", json!("short-run-id")),
        ("run_id", json!("102030405060708090A0B0C0D0E0F0A1")),
        ("action", json!("restart")),
        ("stderr", json!("not permitted")),
    ] {
        let mut record = example();
        record[name] = value;
        assert!(parse(&record).is_err(), "accepted {name}: {record}");
    }
    let mut record = example();
    record["outcome"]["diagnostic"]["message"] = json!("raw text not permitted");
    assert!(parse(&record).is_err());
    let mut record = example();
    record["outcome"]["diagnostic"]["line"] = json!(0);
    assert!(parse(&record).is_err());

    let mut oversized = EXAMPLE.to_vec();
    oversized.resize(MAX_WORKER_OUTCOME_BYTES + 1, b' ');
    assert!(WorkerOutcome::from_json(&oversized).is_err());
    let duplicate =
        String::from_utf8(EXAMPLE.to_vec())
            .unwrap()
            .replacen('{', "{\n  \"version\": \"1\",", 1);
    assert!(WorkerOutcome::from_json(duplicate.as_bytes()).is_err());
}

fn with_line_token(token: &str) -> String {
    std::str::from_utf8(EXAMPLE)
        .unwrap()
        .replacen("\"line\": 1", &format!("\"line\": {token}"), 1)
}

#[test]
fn diagnostic_line_accepts_exact_integral_json_forms() {
    for (token, expected) in [
        ("1", 1),
        ("1.0", 1),
        ("1e0", 1),
        ("0.0100E+2", 1),
        ("100e-2", 1),
        ("4294967295.0", u32::MAX),
        ("4.294967295e9", u32::MAX),
    ] {
        let report = WorkerOutcome::from_json(with_line_token(token).as_bytes())
            .unwrap_or_else(|error| panic!("rejected {token}: {error}"));
        let canonical = serde_json::to_value(report).unwrap();
        assert_eq!(canonical["outcome"]["diagnostic"]["line"], expected);
    }
    let omitted = WorkerOutcome::from_json(with_line_token("null").as_bytes()).unwrap();
    let canonical = serde_json::to_value(omitted).unwrap();
    assert!(canonical["outcome"]["diagnostic"].get("line").is_none());
}

#[test]
fn diagnostic_line_rejects_nonintegral_or_out_of_range_json_forms() {
    for token in [
        "-1",
        "0.0",
        "0e100",
        "1.5",
        "1e-1",
        "1.00000000000000001",
        "4294967295.0000000001",
        "4294967296.0",
        "4.294967296e9",
        "1e9999999999999999999999",
        "\"1\"",
    ] {
        assert!(
            WorkerOutcome::from_json(with_line_token(token).as_bytes()).is_err(),
            "accepted {token}"
        );
    }
}
