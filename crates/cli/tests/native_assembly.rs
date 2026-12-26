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

fn package_plan(f: &Fixture) -> Value {
    let result = f.cli(&["native-source-package-plan", "demo"]);
    assert!(result.status.success(), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn package(f: &Fixture, digest: &str, approve: bool) -> Output {
    let mut args = vec!["native-source-package", "demo", "--manifest-sha256", digest];
    if approve {
        args.push("--approve");
    }
    f.cli(&args)
}

fn package_status(f: &Fixture) -> Output {
    f.cli(&["native-source-package-status", "demo"])
}

fn package_path(f: &Fixture) -> PathBuf {
    f.workspace.join("artifacts/job-demo/native-source-package")
}

#[test]
fn exact_native_package_materializes_all_reviewed_input_and_no_executable() {
    let f = Fixture::new();
    assert!(f.assemble(true, "3", &f.spec).status.success());
    let journal = f.store.events().unwrap();
    let plan = package_plan(&f);
    let path = package_path(&f);
    assert!(!path.exists());
    assert_eq!(
        plan["manifest"]["state"],
        "source_only_unverified_native_package"
    );
    assert_eq!(plan["manifest"]["authority"], "none");
    assert_eq!(plan["manifest"]["revision"], 5);
    assert_eq!(plan["manifest"]["approved_assembly_revision"], 3);
    assert_eq!(plan["manifest"]["source_sha256"], f.source);
    let digest = plan["manifest_sha256"].as_str().unwrap();
    let result = package(&f, digest, true);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        plan
    );
    let manifest = fs::read(path.join("package-manifest.json")).unwrap();
    assert_eq!(sha256(&manifest), digest);
    let files = plan["manifest"]["files"].as_array().unwrap();
    assert_eq!(files.len(), 8);
    for entry in files {
        let name = entry["path"].as_str().unwrap();
        let bytes = fs::read(path.join(name)).unwrap();
        let original = if ["job.json", "source.py"].contains(&name) {
            f.workspace.join("projects/job-demo").join(name)
        } else {
            f.workspace.join("artifacts/job-demo").join(name)
        };
        assert_eq!(bytes, fs::read(original).unwrap());
        assert_eq!(entry["sha256"], sha256(&bytes));
        assert_eq!(entry["bytes"], bytes.len());
    }
    let result = package_status(&f);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        plan
    );
    assert!(!package(&f, digest, true).status.success());
    assert_eq!(f.store.events().unwrap(), journal);
    assert_eq!(f.store.project().unwrap().state, JobState::Drafted);
    assert!(!path.join("draft/target").exists());
}

#[test]
fn native_package_refuses_stale_review_lock_and_existing_destination() {
    let f = Fixture::new();
    assert!(
        !f.cli(&["native-source-package-plan", "demo"])
            .status
            .success()
    );
    assert!(f.assemble(true, "3", &f.spec).status.success());
    let plan = package_plan(&f);
    let digest = plan["manifest_sha256"].as_str().unwrap();
    let path = package_path(&f);
    let journal = f.store.events().unwrap();
    assert!(!package(&f, digest, false).status.success());
    assert!(!package(&f, &"0".repeat(64), true).status.success());
    let writer = f.store.writer().unwrap();
    let lock = f.workspace.join("projects/job-demo/.soulforge/lock");
    let lock_bytes = fs::read(&lock).unwrap();
    assert!(!package(&f, digest, true).status.success());
    assert_eq!(fs::read(lock).unwrap(), lock_bytes);
    drop(writer);
    assert!(!path.exists());
    fs::create_dir(&path).unwrap();
    fs::write(path.join("sentinel"), b"preserve existing destination").unwrap();
    assert!(!package(&f, digest, true).status.success());
    assert!(!package_status(&f).status.success());
    assert_eq!(
        fs::read(path.join("sentinel")).unwrap(),
        b"preserve existing destination"
    );
    assert_eq!(journal, f.store.events().unwrap());
}

#[test]
fn unreviewed_native_build_inputs_fail_closed_without_modifying_them() {
    for name in ["build.rs", ".cargo", "src/extra.rs", "target"] {
        let f = Fixture::new();
        assert!(f.assemble(true, "3", &f.spec).status.success());
        let journal = f.store.events().unwrap();
        let path = f.draft().join(name);
        if [".cargo", "target"].contains(&name) {
            fs::create_dir(&path).unwrap();
            fs::write(path.join("sentinel"), b"unreviewed").unwrap();
        } else {
            fs::write(&path, b"unreviewed").unwrap();
        }
        for command in ["status", "review-plan", "native-source-package-plan"] {
            let result = f.cli(&[command, "demo"]);
            assert!(!result.status.success(), "{name}: {command}: {result:?}");
            assert!(
                String::from_utf8_lossy(&result.stderr).contains("file set"),
                "{result:?}"
            );
        }
        let result = f.cli(&["verify", "demo", "--approve"]);
        assert!(!result.status.success());
        assert!(path.exists());
        assert_eq!(f.store.events().unwrap(), journal);
        assert!(!package_path(&f).exists());
    }
}

#[test]
fn package_status_rejects_changed_package_input_or_file_set() {
    let f = Fixture::new();
    assert!(f.assemble(true, "3", &f.spec).status.success());
    let plan = package_plan(&f);
    let digest = plan["manifest_sha256"].as_str().unwrap();
    assert!(package(&f, digest, true).status.success());
    let base = package_path(&f);
    let journal = f.store.events().unwrap();
    for path in [
        base.join("draft/Cargo.lock"),
        base.join("package-manifest.json"),
        f.draft().join("src/main.rs"),
        f.workspace.join("projects/job-demo/source.py"),
    ] {
        let original = fs::read(&path).unwrap();
        fs::write(&path, b"changed").unwrap();
        assert!(!package_status(&f).status.success());
        fs::write(&path, original).unwrap();
        assert!(package_status(&f).status.success());
    }
    let unexpected = base.join("draft/src/extra.rs");
    fs::write(&unexpected, b"extra package input").unwrap();
    assert!(!package_status(&f).status.success());
    assert_eq!(fs::read(&unexpected).unwrap(), b"extra package input");
    fs::remove_file(&unexpected).unwrap();
    let manifest = base.join("package-manifest.json");
    let original = fs::read(&manifest).unwrap();
    fs::remove_file(&manifest).unwrap();
    assert!(!package_status(&f).status.success());
    fs::write(&manifest, original).unwrap();
    assert!(package_status(&f).status.success());
    assert_eq!(journal, f.store.events().unwrap());
}

#[test]
fn concurrent_native_package_has_exactly_one_winner() {
    let f = Fixture::new();
    assert!(f.assemble(true, "3", &f.spec).status.success());
    let plan = package_plan(&f);
    let digest = plan["manifest_sha256"].as_str().unwrap();
    let journal = f.store.events().unwrap();
    let results = std::thread::scope(|scope| {
        let first = scope.spawn(|| package(&f, digest, true));
        let second = scope.spawn(|| package(&f, digest, true));
        [first.join().unwrap(), second.join().unwrap()]
    });
    assert_eq!(
        results
            .iter()
            .filter(|result| result.status.success())
            .count(),
        1
    );
    assert!(package_status(&f).status.success());
    assert_eq!(journal, f.store.events().unwrap());
}
