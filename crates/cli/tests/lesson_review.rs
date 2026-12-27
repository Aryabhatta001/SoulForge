//! Local metadata review checks. The synthetic verified journal is built
//! directly with the trusted fixture API; no imported code or worker is run.
use serde_json::{Value, json};
use soulforge_core::{
    init_workspace,
    project::{JobAction, JobState, sha256},
    store::JobStore,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
    time::{SystemTime, UNIX_EPOCH},
};

const LESSON: &str = "a1234567890123456789012345678901";
const EVENT: &str = "b1234567890123456789012345678901";

struct Fixture {
    temp: tempfile::TempDir,
    workspace: PathBuf,
    store: JobStore,
    verification: Vec<u8>,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let workspace = temp.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let source = temp.path().join("input.py");
        fs::write(&source, include_bytes!("../../../verification/greeting.py")).unwrap();
        let store = JobStore::import(&workspace, "demo", &source).unwrap();
        let output = workspace.join("artifacts/job-demo");
        let writer = store.writer().unwrap();
        writer.start(JobAction::Analyze).unwrap();
        fs::create_dir(&output).unwrap();
        fs::write(
            output.join("analysis.json"),
            include_bytes!("../../../schemas/analysis.json"),
        )
        .unwrap();
        writer.complete(JobAction::Analyze, b"analysis").unwrap();
        writer.start(JobAction::Draft).unwrap();
        fs::create_dir(output.join("draft")).unwrap();
        fs::create_dir(output.join("draft/src")).unwrap();
        let rust = b"fn main() { println!(\"Hello, SoulForge!\"); }\n";
        let mut contract: Value =
            serde_json::from_slice(include_bytes!("../../../schemas/contract.json")).unwrap();
        contract["rust_sha256"] = json!(sha256(rust));
        fs::write(output.join("draft/src/main.rs"), rust).unwrap();
        fs::write(
            output.join("draft/Cargo.toml"),
            b"[package]\nname=\"fixture\"\nversion=\"0.1.0\"\n",
        )
        .unwrap();
        fs::write(
            output.join("draft/contract.json"),
            serde_json::to_vec(&contract).unwrap(),
        )
        .unwrap();
        writer.complete(JobAction::Draft, b"draft").unwrap();
        let verification = serde_json::to_vec(&json!({
            "status": "passed",
            "images": ["python:3.13-slim", "rust:1.90-slim"],
            "source_sha256": contract["source_sha256"],
            "rust_sha256": contract["rust_sha256"],
            "stdout_sha256": sha256(b"Hello, SoulForge!\n"),
            "python_container_ms": 1.0,
            "rust_build_and_run_container_ms": 2.0
        }))
        .unwrap();
        writer.start(JobAction::Verify).unwrap();
        writer.complete(JobAction::Verify, &verification).unwrap();
        drop(writer);
        assert_eq!(store.project().unwrap().state, JobState::Verified);
        Self {
            temp,
            workspace,
            store,
            verification,
        }
    }

    fn metadata(&self) -> PathBuf {
        self.workspace.join("projects/job-demo/.soulforge")
    }

    fn proposal(&self, expires_at_ms: u64) -> Vec<u8> {
        let project = self.store.project().unwrap();
        let report = project.verification.unwrap();
        let evidence = fs::read(
            self.metadata()
                .join("events")
                .join(format!("{:08}.json", project.revision)),
        )
        .unwrap();
        serde_json::to_vec(&json!({
            "version": "1",
            "job_id": "demo",
            "revision": project.revision,
            "source_sha256": report.source_sha256,
            "rust_sha256": report.rust_sha256,
            "verified_stdout_sha256": report.stdout_sha256,
            "verification_revision": project.revision,
            "evidence_sha256": sha256(&evidence),
            "event_id": EVENT,
            "lesson_id": LESSON,
            "strategy_version": "fixture-v1",
            "kind": "preserve_verified_output",
            "expires_at_ms": expires_at_ms
        }))
        .unwrap()
    }

    fn record(&self) -> String {
        let bytes = self.proposal(now() + 60_000);
        let path = self.temp.path().join("proposal.json");
        fs::write(&path, &bytes).unwrap();
        let digest = sha256(&bytes);
        self.store
            .record_lesson(&path, true, self.store.project().unwrap().revision, &digest)
            .unwrap();
        digest
    }

    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(self.temp.path())
            .env("PATH", "")
            .args(args)
            .args(["--workspace", "workspace"])
            .output()
            .unwrap()
    }

    fn review_path(&self) -> PathBuf {
        self.metadata()
            .join("experience-reviews")
            .join(format!("review-{LESSON}.json"))
    }

    fn reverify(&self) {
        let writer = self.store.writer().unwrap();
        writer.start(JobAction::Verify).unwrap();
        writer
            .complete(JobAction::Verify, &self.verification)
            .unwrap();
    }
}

fn now() -> u64 {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

fn report(output: Output) -> Value {
    assert!(output.status.success(), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn review_cli_acknowledges_only_exact_current_metadata_idempotently() {
    let f = Fixture::new();
    let proposal_digest = f.record();
    let events = f.store.events().unwrap();
    let original = serde_json::to_value(f.store.list_lessons().unwrap()).unwrap();
    let before = report(f.cli(&["lesson-review-plan", "demo", LESSON]));
    assert_eq!(before["authority"], "none");
    assert_eq!(before["acknowledged"], false);
    assert_eq!(before["proposal_sha256"], proposal_digest);
    assert!(!f.review_path().exists());
    let digest = before["review_sha256"].as_str().unwrap();
    assert!(
        !f.cli(&[
            "record-lesson-review",
            "demo",
            LESSON,
            "--review-sha256",
            digest
        ])
        .status
        .success()
    );
    assert!(
        !f.cli(&[
            "record-lesson-review",
            "demo",
            LESSON,
            "--approve",
            "--review-sha256",
            &"0".repeat(64)
        ])
        .status
        .success()
    );
    assert!(!f.review_path().exists());
    let stored = report(f.cli(&[
        "record-lesson-review",
        "demo",
        LESSON,
        "--approve",
        "--review-sha256",
        digest,
    ]));
    assert_eq!(stored["acknowledged"], true);
    assert_eq!(stored["authority"], "none");
    let bytes = fs::read(f.review_path()).unwrap();
    assert_eq!(sha256(&bytes), digest);
    let receipt: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(receipt["authority"], "none");
    assert!(!String::from_utf8_lossy(&bytes).contains("fixture-v1"));
    assert!(!String::from_utf8_lossy(&bytes).contains("Hello, SoulForge!"));
    assert!(receipt.get("scope_sha256").is_some());
    assert_eq!(
        report(f.cli(&[
            "record-lesson-review",
            "demo",
            LESSON,
            "--approve",
            "--review-sha256",
            digest
        ])),
        stored
    );
    assert_eq!(fs::read(f.review_path()).unwrap(), bytes);
    assert_eq!(
        report(f.cli(&["lesson-review-plan", "demo", LESSON])),
        stored
    );
    assert_eq!(
        serde_json::to_value(f.store.list_lessons().unwrap()).unwrap(),
        original
    );
    assert_eq!(f.store.events().unwrap(), events);
}

#[test]
fn review_rejects_lock_revocation_staleness_expiry_and_tampering() {
    let f = Fixture::new();
    let proposal_digest = f.record();
    let plan = f.store.lesson_review_plan(LESSON).unwrap();
    {
        let _writer = f.store.writer().unwrap();
        assert!(f.store.lesson_review_plan(LESSON).is_err());
        assert!(
            f.store
                .record_lesson_review(LESSON, true, &plan.review_sha256)
                .is_err()
        );
    }
    f.store
        .record_lesson_review(LESSON, true, &plan.review_sha256)
        .unwrap();
    let bytes = fs::read(f.review_path()).unwrap();
    fs::write(f.review_path(), b"tampered").unwrap();
    assert!(f.store.lesson_review_plan(LESSON).is_err());
    fs::write(f.review_path(), &bytes).unwrap();
    f.store
        .revoke_lesson(LESSON, true, &proposal_digest)
        .unwrap();
    assert!(f.store.lesson_review_plan(LESSON).is_err());
    assert!(
        f.store
            .record_lesson_review(LESSON, true, &plan.review_sha256)
            .is_err()
    );
    assert_eq!(fs::read(f.review_path()).unwrap(), bytes);

    let stale = Fixture::new();
    stale.record();
    let plan = stale.store.lesson_review_plan(LESSON).unwrap();
    stale.reverify();
    assert!(stale.store.lesson_review_plan(LESSON).is_err());
    assert!(
        stale
            .store
            .record_lesson_review(LESSON, true, &plan.review_sha256)
            .is_err()
    );
    assert!(!stale.review_path().exists());

    let expired = Fixture::new();
    let bytes = expired.proposal(1);
    let root = expired.metadata().join("experience");
    fs::create_dir(&root).unwrap();
    fs::write(
        root.join(format!("lesson-{LESSON}-{}.json", sha256(&bytes))),
        bytes,
    )
    .unwrap();
    assert!(expired.store.lesson_review_plan(LESSON).is_err());
    assert!(!expired.review_path().exists());
}

fn copy_fixture_directory(from: &Path, to: &Path) {
    fs::create_dir(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let destination = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_fixture_directory(&entry.path(), &destination);
        } else {
            assert!(entry.file_type().unwrap().is_file());
            fs::copy(entry.path(), destination).unwrap();
        }
    }
}

#[test]
fn review_digest_and_receipt_cannot_be_transferred_to_a_cloned_workspace() {
    let f = Fixture::new();
    f.record();
    let plan = f.store.lesson_review_plan(LESSON).unwrap();
    let copied = f.temp.path().join("copy");
    copy_fixture_directory(&f.workspace, &copied);
    let other = JobStore::open(&copied, "demo").unwrap();
    let other_plan = other.lesson_review_plan(LESSON).unwrap();
    assert_ne!(plan.review_sha256, other_plan.review_sha256);
    assert_eq!(plan.proposal_sha256, other_plan.proposal_sha256);
    assert!(
        other
            .record_lesson_review(LESSON, true, &plan.review_sha256)
            .is_err()
    );
    f.store
        .record_lesson_review(LESSON, true, &plan.review_sha256)
        .unwrap();
    let copied_root = copied.join("projects/job-demo/.soulforge/experience-reviews");
    fs::create_dir(&copied_root).unwrap();
    fs::copy(
        f.review_path(),
        copied_root.join(format!("review-{LESSON}.json")),
    )
    .unwrap();
    assert!(other.lesson_review_plan(LESSON).is_err());
    assert!(
        other
            .record_lesson_review(LESSON, true, &other_plan.review_sha256)
            .is_err()
    );
}
