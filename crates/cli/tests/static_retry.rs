use serde_json::Value;
use soulforge_core::{
    init_workspace,
    project::{JobAction, JobState, sha256},
    store::{JobStore, STATIC_WORKER_MAX_STARTS},
};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

const FAILED: &str = "[worker_spawn_failed] Cannot spawn Python worker (NotFound)";
const GREETING: &[u8] = include_bytes!("../../../verification/greeting.py");

struct Fixture {
    dir: tempfile::TempDir,
    workspace: PathBuf,
    store: JobStore,
}
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let source = dir.path().join("source.py");
        fs::write(&source, GREETING).unwrap();
        let store = JobStore::import(&workspace, "demo", &source).unwrap();
        Self {
            dir,
            workspace,
            store,
        }
    }
    fn seed_failure(&self, message: &str) {
        let writer = self.store.writer().unwrap();
        writer.start_worker_action(JobAction::Analyze).unwrap();
        writer.fail(JobAction::Analyze, message).unwrap();
    }
    fn command(&self, action: &str, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(self.dir.path())
            .args([action, "demo", "--workspace", "workspace"])
            .args(args)
            .output()
            .unwrap()
    }
    fn retry(&self, rev: &str, source: &str, action: &str, approve: bool) -> Output {
        let mut args = vec![
            "--action",
            action,
            "--revision",
            rev,
            "--source-sha256",
            source,
        ];
        if approve {
            args.push("--approve");
        }
        self.command("retry-static", &args)
    }
}

#[test]
fn journal_budget_counts_initial_and_two_reviewed_starts_under_lock() {
    let f = Fixture::new();
    f.seed_failure(FAILED);
    let expected = sha256(GREETING);
    let state = f.store.project().unwrap();
    assert_eq!(state.state, JobState::Imported);
    assert_eq!(state.revision, 3);
    assert!(state.artifacts.is_empty());
    assert!(!f.command("analyze", &[]).status.success());
    let writer = f.store.writer().unwrap();
    for index in 1..STATIC_WORKER_MAX_STARTS {
        let before = f.store.project().unwrap();
        writer
            .start_reviewed_static_retry(JobAction::Analyze, true, before.revision, &expected)
            .unwrap();
        assert_eq!(
            f.store.project().unwrap().active_action,
            Some(JobAction::Analyze)
        );
        assert!(
            writer
                .start_reviewed_static_retry(
                    JobAction::Analyze,
                    true,
                    before.revision + 1,
                    &expected
                )
                .is_err()
        );
        writer.fail(JobAction::Analyze, FAILED).unwrap();
        let after = f.store.project().unwrap();
        assert_eq!(after.state, JobState::Imported);
        assert_eq!(after.revision, 3 + 2 * index as u64);
    }
    let before = f.store.events().unwrap();
    assert!(
        writer
            .start_reviewed_static_retry(JobAction::Analyze, true, 7, &expected)
            .unwrap_err()
            .to_string()
            .contains("budget")
    );
    assert_eq!(before, f.store.events().unwrap());
    drop(writer);
    let result = f.retry("7", &expected, "analyze", true);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("budget"));
    assert_eq!(before, f.store.events().unwrap());
}

#[test]
fn retry_requires_approval_exact_identity_and_no_residual_or_lock() {
    let f = Fixture::new();
    f.seed_failure(FAILED);
    let expected = sha256(GREETING);
    let before = f.store.events().unwrap();
    for result in [
        f.retry("3", &expected, "analyze", false),
        f.retry("2", &expected, "analyze", true),
        f.retry("3", &"0".repeat(64), "analyze", true),
        f.retry("3", &expected, "draft", true),
        f.retry("3", &expected, "verify", true),
    ] {
        assert!(!result.status.success(), "{result:?}");
        assert!(result.stdout.is_empty());
    }
    let slot = f.workspace.join("artifacts/job-demo");
    fs::create_dir(&slot).unwrap();
    fs::write(slot.join("sentinel"), b"retained partial fixture").unwrap();
    assert!(!f.retry("3", &expected, "analyze", true).status.success());
    assert_eq!(
        fs::read(slot.join("sentinel")).unwrap(),
        b"retained partial fixture"
    );
    let writer = f.store.writer().unwrap();
    let lock = f.workspace.join("projects/job-demo/.soulforge/lock");
    let lock_before = fs::read(&lock).unwrap();
    assert!(!f.retry("3", &expected, "analyze", true).status.success());
    assert_eq!(lock_before, fs::read(lock).unwrap());
    assert_eq!(before, f.store.events().unwrap());
    drop(writer);
    fs::write(
        f.workspace.join("projects/job-demo/source.py"),
        b"changed synthetic fixture",
    )
    .unwrap();
    assert!(!f.retry("3", &expected, "analyze", true).status.success());
    assert_eq!(before, f.store.events().unwrap());
}

#[test]
fn ambiguous_or_started_child_failures_are_never_retry_authority() {
    for message in [
        "[worker_wait_failed] Worker terminal state unknown (Other); do not retry",
        "[worker_launch_failed] Cannot launch Python worker (NotFound)",
        "[worker_exit_failure] worker exited with code 1 (stdout: 0 bytes; stderr: 0 bytes)",
        "[worker_spawn_failed] Cannot spawn Python worker (Other)",
    ] {
        let f = Fixture::new();
        f.seed_failure(message);
        let before = f.store.events().unwrap();
        assert!(
            !f.retry("3", &sha256(GREETING), "analyze", true)
                .status
                .success()
        );
        assert!(!f.command("analyze", &[]).status.success());
        assert_eq!(before, f.store.events().unwrap());
    }
    let f = Fixture::new();
    let writer = f.store.writer().unwrap();
    writer.start_worker_action(JobAction::Analyze).unwrap();
    drop(writer);
    assert!(
        !f.retry("2", &sha256(GREETING), "analyze", true)
            .status
            .success()
    );
    assert_eq!(
        f.store.project().unwrap().active_action,
        Some(JobAction::Analyze)
    );
}

#[test]
#[ignore = "explicit Python 3.13/static producer integration, synthetic prior spawn-failure event"]
fn reviewed_retry_runs_the_real_static_greeting_worker() {
    let f = Fixture::new();
    f.seed_failure(FAILED); // test-owned synthetic journal evidence, not an observed Python failure
    let result = f.retry("3", &sha256(GREETING), "analyze", true);
    assert!(result.status.success(), "{result:?}");
    let state = f.store.project().unwrap();
    assert_eq!(state.state, JobState::Analyzed);
    assert_eq!(state.revision, 5);
    assert!(state.active_action.is_none());
    let ir = f.command("ir", &[]);
    assert!(ir.status.success(), "{ir:?}");
    let report: Value = serde_json::from_slice(&ir.stdout).unwrap();
    assert_eq!(report["source"]["sha256"], sha256(GREETING));
    assert_eq!(f.store.events().unwrap().len(), 5);
    assert!(
        !f.retry("3", &sha256(GREETING), "analyze", true)
            .status
            .success()
    );
    assert_eq!(f.store.events().unwrap().len(), 5);

    let writer = f.store.writer().unwrap();
    writer.start_worker_action(JobAction::Draft).unwrap();
    writer.fail(JobAction::Draft, FAILED).unwrap();
    drop(writer);
    let result = f.retry("7", &sha256(GREETING), "draft", true);
    assert!(result.status.success(), "{result:?}");
    let drafted = f.store.project().unwrap();
    assert_eq!(drafted.state, JobState::Drafted);
    assert_eq!(drafted.revision, 9);
    assert!(drafted.active_action.is_none());
    assert_eq!(f.store.events().unwrap().len(), 9);
    let contract: Value = serde_json::from_slice(
        &fs::read(f.workspace.join("artifacts/job-demo/draft/contract.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(contract["source_sha256"], sha256(GREETING));
    assert_eq!(contract["stdout"], "Hello, SoulForge!\n");
    assert!(
        !f.retry("7", &sha256(GREETING), "draft", true)
            .status
            .success()
    );
    assert_eq!(f.store.events().unwrap().len(), 9);
}
