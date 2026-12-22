use serde_json::Value;
use soulforge_core::{
    init_workspace,
    project::{JobAction, JobState, sha256},
    store::JobStore,
};
use std::{
    fs,
    path::PathBuf,
    process::{Command, Output},
};

struct Fixture {
    dir: tempfile::TempDir,
    store: JobStore,
    workspace: PathBuf,
    source: String,
    spec: String,
}
impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let workspace = dir.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let source = include_bytes!("../../../verification/greeting.py");
        let input = dir.path().join("input.py");
        fs::write(&input, source).unwrap();
        let store = JobStore::import(&workspace, "demo", &input).unwrap();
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
        let spec = include_bytes!("../../../schemas/app-spec.json");
        fs::write(dir.path().join("spec.json"), spec).unwrap();
        Self {
            dir,
            store,
            workspace,
            source: sha256(source),
            spec: sha256(spec),
        }
    }
    fn draft(&self) -> PathBuf {
        self.workspace.join("artifacts/job-demo/draft")
    }
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(self.dir.path())
            .env("PATH", "")
            .args(args)
            .output()
            .unwrap()
    }
    fn assemble(&self, approve: bool, revision: &str, spec: &str) -> Output {
        let mut args = vec![
            "assemble-greeting",
            "demo",
            "spec.json",
            "--workspace",
            "workspace",
            "--revision",
            revision,
            "--source-sha256",
            &self.source,
            "--spec-sha256",
            spec,
        ];
        if approve {
            args.push("--approve")
        }
        self.cli(&args)
    }
}
#[test]
fn exact_approved_fixture_assembles_native_draft_and_lock_without_execution() {
    let f = Fixture::new();
    let result = f.assemble(true, "3", &f.spec);
    assert!(result.status.success(), "{result:?}");
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["approved_revision"], 3);
    assert_eq!(report["committed_revision"], 5);
    assert_eq!(report["spec_sha256"], f.spec);
    let draft = f.draft();
    let lock = fs::read(draft.join("Cargo.lock")).unwrap();
    assert_eq!(report["cargo_lock_sha256"], sha256(&lock));
    assert_eq!(
        fs::read(draft.join("app-spec.json")).unwrap(),
        include_bytes!("../../../schemas/app-spec.json")
    );
    let cargo = fs::read_to_string(draft.join("Cargo.toml")).unwrap();
    assert!(cargo.contains("[dependencies]\n\n[package.metadata.soulforge-native]"));
    assert!(cargo.contains(&f.spec));
    assert!(cargo.contains(&sha256(&lock)));
    let project = f.store.project().unwrap();
    assert_eq!(project.state, JobState::Drafted);
    assert_eq!(project.revision, 5);
    assert!(project.verification.is_none());
    let prior = f.store.events().unwrap();
    let review = f.cli(&["review-plan", "demo", "--workspace", "workspace"]);
    assert!(review.status.success(), "{review:?}");
    let review: Value = serde_json::from_slice(&review.stdout).unwrap();
    assert_eq!(
        review["native_assembly"]["cargo_lock_sha256"],
        sha256(&lock)
    );
    assert_eq!(review["native_assembly"]["approved_revision"], 3);
    for action in ["verify", "export"] {
        let stopped = f.cli(&[action, "demo", "--workspace", "workspace", "--approve"]);
        assert!(!stopped.status.success());
        assert!(String::from_utf8_lossy(&stopped.stderr).contains("lock-aware"));
        assert_eq!(prior, f.store.events().unwrap());
    }
    assert!(!f.assemble(true, "3", &f.spec).status.success());
    assert_eq!(prior, f.store.events().unwrap());
    // A regular edit to a generated lock file invalidates integrity, and does not run anything.
    fs::write(draft.join("Cargo.lock"), b"# edited fixture lock\n").unwrap();
    assert!(
        !f.cli(&["status", "demo", "--workspace", "workspace", "--json"])
            .status
            .success()
    );
    assert_eq!(prior, f.store.events().unwrap());
}
#[test]
fn approval_revision_digest_and_lock_are_required_before_any_draft_files() {
    let f = Fixture::new();
    let prior = f.store.events().unwrap();
    assert!(!f.assemble(false, "3", &f.spec).status.success());
    assert!(!f.assemble(true, "2", &f.spec).status.success());
    assert!(!f.assemble(true, "3", &"0".repeat(64)).status.success());
    let writer = f.store.writer().unwrap();
    assert!(!f.assemble(true, "3", &f.spec).status.success());
    drop(writer);
    assert_eq!(prior, f.store.events().unwrap());
    assert!(!f.draft().exists());
}

#[test]
fn native_marked_candidate_cannot_be_adopted_as_a_legacy_job() {
    let f = Fixture::new();
    assert!(f.assemble(true, "3", &f.spec).status.success());
    let legacy = f.dir.path().join("legacy");
    init_workspace(&legacy).unwrap();
    let project = legacy.join("projects/job-demo");
    let artifact = legacy.join("artifacts/job-demo");
    fs::create_dir(&project).unwrap();
    fs::create_dir_all(artifact.join("draft/src")).unwrap();
    for name in ["job.json", "source.py"] {
        fs::copy(
            f.workspace.join("projects/job-demo").join(name),
            project.join(name),
        )
        .unwrap();
    }
    for name in [
        "analysis.json",
        "draft/Cargo.toml",
        "draft/Cargo.lock",
        "draft/app-spec.json",
        "draft/contract.json",
        "draft/src/main.rs",
    ] {
        fs::copy(
            f.workspace.join("artifacts/job-demo").join(name),
            artifact.join(name),
        )
        .unwrap();
    }
    let result = f.cli(&["track", "demo", "--workspace", "legacy"]);
    assert!(!result.status.success());
    assert!(!project.join(".soulforge").exists());
}

#[test]
fn native_fixture_does_not_assemble_a_different_valid_spec() {
    let f = Fixture::new();
    let before = f.store.events().unwrap();
    let path = f.dir.path().join("spec.json");
    let mut changed: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    changed["unknowns"] = serde_json::json!(["Additional scope remains unknown"]);
    let bytes = serde_json::to_vec(&changed).unwrap();
    fs::write(path, &bytes).unwrap();
    let report = f.assemble(true, "3", &sha256(&bytes));
    assert!(!report.status.success());
    assert_eq!(before, f.store.events().unwrap());
    assert!(!f.draft().exists());
}
