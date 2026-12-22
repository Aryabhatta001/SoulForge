//! Offline non-promotion acceptance gate; this never launches a worker.
use serde_json::{Value, json};
use soulforge_core::{
    contracts::WorkerOutcome,
    init_workspace,
    project::{JobAction, JobState},
    store::JobStore,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

const JOB: &str = "fixture";
const RUN: &str = "2d30397adb29400da1e98541bfc43b60";
const REQUEST: &str = "3e41408bec30511eb2f09652c0d54c71";

struct Fixture {
    temp: tempfile::TempDir,
    workspace: PathBuf,
    store: JobStore,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let workspace = temp.path().join("workspace");
        let input = temp.path().join("input.py");
        init_workspace(&workspace).unwrap();
        fs::write(&input, b"# trusted acceptance fixture; never executed\n").unwrap();
        let store = JobStore::import(&workspace, JOB, &input).unwrap();
        Self {
            temp,
            workspace,
            store,
        }
    }

    fn project(&self) -> PathBuf {
        self.workspace.join("projects/job-fixture")
    }

    fn journal(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let mut records = fs::read_dir(self.project().join(".soulforge/events"))
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                let name = PathBuf::from(path.file_name().unwrap());
                (name, fs::read(path).unwrap())
            })
            .collect::<Vec<_>>();
        records.sort_by(|left, right| left.0.cmp(&right.0));
        records
    }

    fn cli<'a>(&self, args: impl IntoIterator<Item = &'a std::ffi::OsStr>) -> Output {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(self.temp.path())
            .env("PATH", "")
            .args(args)
            .output()
            .unwrap()
    }

    fn inspect(&self, command: &str, tail: &[&str]) -> Output {
        self.cli(
            [
                command.as_ref(),
                JOB.as_ref(),
                "--workspace".as_ref(),
                self.workspace.as_os_str(),
            ]
            .into_iter()
            .chain(tail.iter().map(|word| std::ffi::OsStr::new(*word))),
        )
    }

    fn validate_report(&self, outcome: Value) -> WorkerOutcome {
        let report_path = self.temp.path().join("outcome.json");
        let report = json!({
            "version": "1",
            "job_id": JOB,
            "run_id": RUN,
            "action": "analyze",
            "outcome": outcome
        });
        fs::write(&report_path, serde_json::to_vec(&report).unwrap()).unwrap();
        let validation = self.cli([
            "validate".as_ref(),
            report_path.as_os_str(),
            "--kind".as_ref(),
            "worker-outcome".as_ref(),
            "--json".as_ref(),
        ]);
        assert_eq!(
            json_report(validation),
            json!({"version": "1", "kind": "worker-outcome", "valid": true, "diagnostics": []})
        );

        let validated = WorkerOutcome::read(Path::new(&report_path)).unwrap();
        validated
            .ensure_identity(JOB, RUN, JobAction::Analyze)
            .unwrap();
        validated
    }
}

fn json_report(output: Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn matching_completion_does_not_promote_a_partial_artifact() {
    let fixture = Fixture::new();
    let writer = fixture.store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let slot = fixture.workspace.join("artifacts/job-fixture");
    fs::create_dir(&slot).unwrap();
    let candidate = slot.join("analysis.json");
    fs::write(&candidate, b"synthetic partial output").unwrap();
    let journal = fixture.journal();
    let lock = fixture.project().join(".soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();

    fixture.validate_report(json!({"status":"completed","output":"artifact_candidate"}));
    let status = json_report(fixture.inspect("status", &["--json"]));
    assert_eq!(status["state"], "imported");
    assert_eq!(status["active_action"], "analyze");
    assert_eq!(status["artifacts"], json!([]));
    let plan = json_report(fixture.inspect("recovery-plan", &[]));
    assert_eq!(plan["uncommitted_outputs"], json!(["analysis_directory"]));
    assert_eq!(plan["recommendation"], "review_lock");
    assert_eq!(fixture.journal(), journal);
    assert_eq!(fs::read(&candidate).unwrap(), b"synthetic partial output");
    assert_eq!(fs::read(lock).unwrap(), lock_bytes);
}

#[test]
fn matching_cancellation_ack_does_not_record_cancellation_or_release_the_lock() {
    let fixture = Fixture::new();
    let writer = fixture.store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let journal = fixture.journal();
    let lock = fixture.project().join(".soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();

    let ack = fixture.validate_report(json!({
        "status": "cancelled",
        "request_id": REQUEST,
        "acknowledgement": "owned_children_stopped",
        "output": "none"
    }));
    ack.ensure_cancellation_request(REQUEST).unwrap();
    let state = fixture.store.project().unwrap();
    assert_eq!(state.state, JobState::Imported);
    assert_eq!(state.active_action, Some(JobAction::Analyze));
    let plan = json_report(fixture.inspect("recovery-plan", &[]));
    assert_eq!(plan["lock_observed"], true);
    assert_eq!(plan["unfinished_action"], "analyze");
    assert_eq!(plan["recommendation"], "review_lock");
    assert_eq!(fixture.journal(), journal);
    assert_eq!(fs::read(lock).unwrap(), lock_bytes);
}

#[test]
fn matching_completion_does_not_override_input_integrity_checks() {
    let fixture = Fixture::new();
    let journal = fixture.journal();
    fs::write(
        fixture.project().join("source.py"),
        b"# changed synthetic input; never executed\n",
    )
    .unwrap();
    fixture.validate_report(json!({"status":"completed","output":"artifact_candidate"}));

    for (command, tail) in [("status", &["--json"][..]), ("recovery-plan", &[][..])] {
        let result = fixture.inspect(command, tail);
        assert_eq!(result.status.code(), Some(1), "{result:?}");
        assert!(String::from_utf8_lossy(&result.stderr).contains("source changed"));
    }
    assert_eq!(fixture.journal(), journal);
}

#[test]
fn shared_handoff_matches_independent_run_and_revision_without_progress() {
    let fixture = Fixture::new();
    let writer = fixture.store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let journal = fixture.journal();
    let lock = fixture.project().join(".soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();
    fs::write(
        fixture.temp.path().join("handoff.json"),
        include_bytes!("../../../schemas/worker-outcome-handoff.json"),
    )
    .unwrap();

    let inspect = |run_id: &str, revision: &str| {
        fixture.inspect(
            "inspect-worker-outcome",
            &[
                "handoff.json",
                "--run-id",
                run_id,
                "--action",
                "analyze",
                "--revision",
                revision,
            ],
        )
    };
    let report = json_report(inspect(RUN, "2"));
    assert_eq!(report["version"], "1");
    assert_eq!(report["kind"], "worker_outcome_inspection");
    assert_eq!(report["revision"], 2);
    assert_eq!(report["state"], "imported");
    assert_eq!(report["unfinished_action"], "analyze");
    assert_eq!(report["reported_outcome"]["outcome"]["status"], "completed");
    assert_eq!(report["authority"], "none");
    assert!(
        !inspect("2d30397adb29400da1e98541bfc43b61", "2")
            .status
            .success()
    );
    assert!(!inspect(RUN, "1").status.success());
    assert_eq!(fixture.journal(), journal);
    assert_eq!(fs::read(lock).unwrap(), lock_bytes);
}

#[test]
fn shared_handoff_cancellation_needs_expected_request_without_progress() {
    let fixture = Fixture::new();
    let writer = fixture.store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let journal = fixture.journal();
    let lock = fixture.project().join(".soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();
    fixture.validate_report(json!({
        "status": "cancelled",
        "request_id": REQUEST,
        "acknowledgement": "owned_children_stopped",
        "output": "none"
    }));
    let args = [
        "outcome.json",
        "--run-id",
        RUN,
        "--action",
        "analyze",
        "--revision",
        "2",
    ];
    assert!(
        !fixture
            .inspect("inspect-worker-outcome", &args)
            .status
            .success()
    );
    let mut args = args.to_vec();
    args.extend(["--request-id", REQUEST]);
    let report = json_report(fixture.inspect("inspect-worker-outcome", &args));
    assert_eq!(report["reported_outcome"]["outcome"]["status"], "cancelled");
    assert_eq!(report["authority"], "none");
    assert_eq!(fixture.journal(), journal);
    assert_eq!(fs::read(lock).unwrap(), lock_bytes);
}

#[test]
fn attempt_plan_counts_committed_starts_without_granting_retry_authority() {
    let fixture = Fixture::new();
    let plan = |max| {
        json_report(fixture.inspect(
            "attempt-plan",
            &["--action", "analyze", "--max-attempts", max],
        ))
    };
    let initial = plan("2");
    assert_eq!(initial["revision"], 1);
    assert_eq!(initial["started"], 0);
    assert_eq!(initial["remaining"], 2);
    assert_eq!(initial["state_allows_action"], true);
    assert_eq!(initial["authority"], "none");
    for _ in 0..2 {
        let writer = fixture.store.writer().unwrap();
        writer.start(JobAction::Analyze).unwrap();
        writer.fail(JobAction::Analyze, "fixture failure").unwrap();
    }
    let journal = fixture.journal();
    let exhausted = plan("2");
    assert_eq!(exhausted["revision"], 5);
    assert_eq!(exhausted["source_sha256"], initial["source_sha256"]);
    assert_eq!(exhausted["started"], 2);
    assert_eq!(exhausted["failed"], 2);
    assert_eq!(exhausted["succeeded"], 0);
    assert_eq!(exhausted["remaining"], 0);
    assert_eq!(exhausted["exhausted"], true);
    assert!(
        exhausted["blockers"]
            .as_array()
            .unwrap()
            .contains(&json!("requested_budget_exhausted"))
    );
    assert_eq!(exhausted["authority"], "none");
    let separate = json_report(fixture.inspect(
        "attempt-plan",
        &["--action", "draft", "--max-attempts", "2"],
    ));
    assert_eq!(separate["started"], 0);
    assert_eq!(separate["state_allows_action"], false);
    assert!(
        !fixture
            .inspect(
                "attempt-plan",
                &["--action", "analyze", "--max-attempts", "0"]
            )
            .status
            .success()
    );
    assert_eq!(fixture.journal(), journal);
}

#[test]
fn attempt_plan_counts_unfinished_start_and_preserves_lock_and_output() {
    let fixture = Fixture::new();
    let writer = fixture.store.writer().unwrap();
    writer.start(JobAction::Analyze).unwrap();
    let slot = fixture.workspace.join("artifacts/job-fixture");
    fs::create_dir(&slot).unwrap();
    let candidate = slot.join("analysis.json");
    fs::write(&candidate, b"synthetic partial output").unwrap();
    let journal = fixture.journal();
    let lock = fixture.project().join(".soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();
    let plan = json_report(fixture.inspect(
        "attempt-plan",
        &["--action", "analyze", "--max-attempts", "2"],
    ));
    assert_eq!(plan["started"], 1);
    assert_eq!(plan["remaining"], 1);
    assert_eq!(plan["unfinished"], true);
    assert_eq!(plan["authority"], "none");
    let blockers = plan["blockers"].as_array().unwrap();
    for blocker in [
        "writer_lock_observed",
        "unfinished_action",
        "uncommitted_outputs",
        "worker_protocol_and_human_review_required",
    ] {
        assert!(blockers.contains(&json!(blocker)));
    }
    assert_eq!(fixture.journal(), journal);
    assert_eq!(fs::read(lock).unwrap(), lock_bytes);
    assert_eq!(fs::read(candidate).unwrap(), b"synthetic partial output");
}
