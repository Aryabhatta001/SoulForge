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

fn native_fixture_plan(f: &Fixture) -> Value {
    let result = f.cli(&["native-fixture-plan", "demo"]);
    assert!(result.status.success(), "{result:?}");
    serde_json::from_slice(&result.stdout).unwrap()
}

fn fixture_run(f: &Fixture, digest: &str, approve: bool) -> Output {
    let mut args = vec!["verify-native-fixture", "demo", "--plan-sha256", digest];
    if approve {
        args.push("--approve");
    }
    f.cli(&args)
}

fn prepare_native_fixture(f: &Fixture) -> Value {
    assert!(f.assemble(true, "3", &f.spec).status.success());
    let plan = package_plan(f);
    assert!(
        package(f, plan["manifest_sha256"].as_str().unwrap(), true)
            .status
            .success()
    );
    native_fixture_plan(f)
}

#[test]
fn native_fixture_approval_binds_package_and_rejects_without_running() {
    let f = Fixture::new();
    assert!(!f.cli(&["native-fixture-plan", "demo"]).status.success());
    assert!(f.assemble(true, "3", &f.spec).status.success());
    assert!(!f.cli(&["native-fixture-plan", "demo"]).status.success());
    let package = package_plan(&f);
    let package_digest = package["manifest_sha256"].as_str().unwrap();
    assert!(self::package(&f, package_digest, true).status.success());
    let plan = native_fixture_plan(&f);
    let digest = plan["plan_sha256"].as_str().unwrap();
    let journal = f.store.events().unwrap();
    let run_path = f.workspace.join("artifacts/job-demo/native-fixture-run");
    assert_eq!(plan["plan"]["revision"], 5);
    assert_eq!(plan["plan"]["authority"], "none");
    assert_eq!(plan["plan"]["package_manifest_sha256"], package_digest);
    assert_eq!(
        plan["plan"]["protocol"],
        "docker-local-locked-native-single-fixture-v2"
    );
    assert_eq!(
        plan["plan"]["expected_stdout_sha256"],
        sha256(b"Hello, SoulForge!\n")
    );
    assert_ne!(digest, package_digest);
    assert_eq!(native_fixture_plan(&f), plan);
    assert!(!fixture_run(&f, digest, false).status.success());
    assert!(!fixture_run(&f, package_digest, true).status.success());
    assert!(!fixture_run(&f, &"0".repeat(64), true).status.success());
    let writer = f.store.writer().unwrap();
    assert!(!fixture_run(&f, digest, true).status.success());
    drop(writer);
    assert!(!run_path.exists());
    assert!(!f.cli(&["native-fixture-status", "demo"]).status.success());
    let extra = package_path(&f).join("draft/build.rs");
    fs::write(&extra, b"not reviewed").unwrap();
    assert!(!f.cli(&["native-fixture-plan", "demo"]).status.success());
    assert!(!fixture_run(&f, digest, true).status.success());
    assert_eq!(fs::read(&extra).unwrap(), b"not reviewed");
    fs::remove_file(&extra).unwrap();
    assert_eq!(native_fixture_plan(&f), plan);
    fs::create_dir(&run_path).unwrap();
    fs::write(run_path.join("sentinel"), b"keep reserved").unwrap();
    assert!(!fixture_run(&f, digest, true).status.success());
    assert_eq!(
        fs::read(run_path.join("sentinel")).unwrap(),
        b"keep reserved"
    );
    assert_eq!(f.store.events().unwrap(), journal);
}

#[test]
#[ignore = "explicit project-owned fixture Docker execution; pinned cached image required"]
fn reviewed_native_single_fixture_matches_expected_and_cleans_up() {
    assert_eq!(
        std::env::var("SOULFORGE_NATIVE_FIXTURE_TEST").as_deref(),
        Ok("1")
    );
    let f = Fixture::new();
    let plan = prepare_native_fixture(&f);
    let digest = plan["plan_sha256"].as_str().unwrap();
    let journal = f.store.events().unwrap();
    let run = f.cli(&["verify", "demo", "--approve", "--native-sha256", digest]);
    assert!(run.status.success(), "{run:?}");
    let result: Value = serde_json::from_slice(&run.stdout).unwrap();
    assert_eq!(result["state"], "fixture_output_matched");
    assert_eq!(result["plan_sha256"], digest);
    assert_eq!(
        result["stdout_sha256"],
        plan["plan"]["expected_stdout_sha256"]
    );
    assert_eq!(result["exit_code"], 0);
    let path = f.workspace.join("artifacts/job-demo/native-fixture-run");
    let status = || f.cli(&["native-fixture-status", "demo"]);
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        result
    );
    for (name, field) in [
        ("sandbox.json", "sandbox_receipt_sha256"),
        ("cleanup.json", "cleanup_receipt_sha256"),
    ] {
        let receipt = path.join(name);
        let exact = fs::read(&receipt).unwrap();
        assert_eq!(result[field], sha256(&exact));
        let mut altered: Value = serde_json::from_slice(&exact).unwrap();
        altered["plan_sha256"] = serde_json::json!("wrong");
        fs::write(&receipt, serde_json::to_vec(&altered).unwrap()).unwrap();
        assert!(!status().status.success());
        let saved_result = fs::read(path.join("result.json")).unwrap();
        let mut modified = result.clone();
        modified[field] = serde_json::json!(sha256(&fs::read(&receipt).unwrap()));
        fs::write(
            path.join("result.json"),
            serde_json::to_vec(&modified).unwrap(),
        )
        .unwrap();
        assert!(!status().status.success());
        fs::write(path.join("result.json"), saved_result).unwrap();
        fs::write(&receipt, exact).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&status().stdout).unwrap(),
            result
        );
    }
    assert!(!fixture_run(&f, digest, true).status.success());
    assert_eq!(f.store.events().unwrap(), journal);
    assert_eq!(f.store.project().unwrap().state, JobState::Drafted);
    assert!(f.store.project().unwrap().verification.is_none());
    verify_evidence_export(&f);
    verify_binary_export(&f, &result);
    verify_repair(&f, &result);
    verify_native_handoff(&f, &result);
    println!(
        "NATIVE_SINGLE_FIXTURE_RESULT {}",
        serde_json::to_string(&result).unwrap()
    );
}

#[test]
fn native_evidence_export_requires_validated_fixture_before_reservation() {
    let f = Fixture::new();
    prepare_native_fixture(&f);
    let journal = f.store.events().unwrap();
    let path = f
        .workspace
        .join("artifacts/job-demo/native-fixture-evidence");
    assert!(
        !f.cli(&["native-evidence-export-plan", "demo"])
            .status
            .success()
    );
    assert!(
        !f.cli(&[
            "export-native-evidence",
            "demo",
            "--approve",
            "--manifest-sha256",
            &"0".repeat(64)
        ])
        .status
        .success()
    );
    assert!(!path.exists());
    assert!(
        !f.cli(&["native-evidence-export-status", "demo"])
            .status
            .success()
    );
    assert_eq!(journal, f.store.events().unwrap());
}

fn verify_evidence_export(f: &Fixture) {
    let journal = f.store.events().unwrap();
    let plan = f.cli(&["native-evidence-export-plan", "demo"]);
    assert!(plan.status.success(), "{plan:?}");
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    let digest = plan["manifest_sha256"].as_str().unwrap();
    assert_eq!(
        plan["manifest"]["state"],
        "local_native_fixture_evidence_only"
    );
    assert_eq!(plan["manifest"]["authority"], "none");
    assert_eq!(plan["manifest"]["files"].as_array().unwrap().len(), 16);
    let export = |approved: bool, hash: &str| {
        let mut args = vec!["export-native-evidence", "demo", "--manifest-sha256", hash];
        if approved {
            args.push("--approve");
        }
        f.cli(&args)
    };
    let base = f
        .workspace
        .join("artifacts/job-demo/native-fixture-evidence");
    let status = || f.cli(&["native-evidence-export-status", "demo"]);
    assert!(!export(false, digest).status.success());
    assert!(!export(true, &"0".repeat(64)).status.success());
    let lock = f.store.writer().unwrap();
    assert!(!export(true, digest).status.success());
    drop(lock);
    assert!(!base.exists());
    let result = export(true, digest);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap(),
        plan
    );
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        plan
    );
    assert!(!export(true, digest).status.success());
    assert_eq!(
        sha256(&fs::read(base.join("evidence-manifest.json")).unwrap()),
        digest
    );
    for record in plan["manifest"]["files"].as_array().unwrap() {
        let path = base.join(record["path"].as_str().unwrap());
        let exact = fs::read(&path).unwrap();
        assert_eq!(record["sha256"], sha256(&exact));
        assert_eq!(record["bytes"], exact.len());
        fs::write(&path, b"changed").unwrap();
        assert!(!status().status.success(), "{path:?}");
        fs::write(&path, exact).unwrap();
    }
    let extra = base.join("unreviewed.exe");
    fs::write(&extra, b"inert extra entry").unwrap();
    assert!(!status().status.success());
    assert_eq!(fs::read(&extra).unwrap(), b"inert extra entry");
    fs::remove_file(extra).unwrap();
    let upstream = f
        .workspace
        .join("artifacts/job-demo/native-fixture-run/cleanup.json");
    let exact = fs::read(&upstream).unwrap();
    fs::write(&upstream, b"changed").unwrap();
    assert!(!status().status.success());
    fs::write(&upstream, exact).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        plan
    );
    assert_eq!(journal, f.store.events().unwrap());
    println!("NATIVE_EVIDENCE_EXPORT {}", digest);
}

#[test]
fn native_binary_export_refuses_without_prior_verified_evidence() {
    let f = Fixture::new();
    prepare_native_fixture(&f);
    let journal = f.store.events().unwrap();
    assert!(
        !f.cli(&["native-binary-export-plan", "demo"])
            .status
            .success()
    );
    assert!(
        !f.cli(&[
            "export-native-binary",
            "demo",
            "--approve",
            "--plan-sha256",
            &"0".repeat(64)
        ])
        .status
        .success()
    );
    assert!(
        !f.workspace
            .join("artifacts/job-demo/native-binary-export")
            .exists()
    );
    assert!(
        !f.cli(&["native-binary-export-status", "demo"])
            .status
            .success()
    );
    assert_eq!(journal, f.store.events().unwrap());
}

fn verify_binary_export(f: &Fixture, prior: &Value) {
    let journal = f.store.events().unwrap();
    let plan = f.cli(&["native-binary-export-plan", "demo"]);
    assert!(plan.status.success(), "{plan:?}");
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    let hash = plan["plan_sha256"].as_str().unwrap();
    assert_eq!(
        plan["plan"]["expected_artifact_sha256"],
        prior["artifact_sha256"]
    );
    assert_eq!(plan["plan"]["authority"], "none");
    let export = |approved: bool, digest: &str| {
        let mut args = vec!["export-native-binary", "demo", "--plan-sha256", digest];
        if approved {
            args.push("--approve");
        }
        f.cli(&args)
    };
    let base = f.workspace.join("artifacts/job-demo/native-binary-export");
    let status = || f.cli(&["native-binary-export-status", "demo"]);
    assert!(!export(false, hash).status.success());
    assert!(!export(true, &"0".repeat(64)).status.success());
    let lock = f.store.writer().unwrap();
    assert!(!export(true, hash).status.success());
    drop(lock);
    assert!(!base.exists());
    let out = export(true, hash);
    assert!(out.status.success(), "{out:?}");
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["plan"], plan);
    assert_eq!(
        result["fixture"]["artifact_sha256"],
        prior["artifact_sha256"]
    );
    assert_eq!(result["fixture"]["stdout_sha256"], prior["stdout_sha256"]);
    assert_eq!(result["fixture"]["exit_code"], 0);
    let artifact = base.join("soulforge-greeting-linux-x86_64");
    let bytes = fs::read(&artifact).unwrap();
    assert_eq!(sha256(&bytes), prior["artifact_sha256"].as_str().unwrap());
    assert_eq!(result["artifact_bytes"], bytes.len());
    assert_eq!(&bytes[..7], b"\x7fELF\x02\x01\x01");
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        result
    );
    assert!(!export(true, hash).status.success());
    fs::write(&artifact, b"changed").unwrap();
    assert!(!status().status.success());
    fs::write(&artifact, bytes).unwrap();
    let extra = base.join("extra");
    fs::write(&extra, b"inert").unwrap();
    assert!(!status().status.success());
    fs::remove_file(extra).unwrap();
    let receipt = base.join("cleanup.json");
    let exact = fs::read(&receipt).unwrap();
    fs::write(&receipt, b"changed").unwrap();
    assert!(!status().status.success());
    fs::write(&receipt, exact).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        result
    );
    assert_eq!(journal, f.store.events().unwrap());
    println!(
        "NATIVE_BINARY_EXPORT {}",
        serde_json::to_string(&result).unwrap()
    );
}

#[test]
fn native_repair_refuses_without_verified_binary() {
    let f = Fixture::new();
    prepare_native_fixture(&f);
    let journal = f.store.events().unwrap();
    assert!(!f.cli(&["native-repair-plan", "demo"]).status.success());
    assert!(
        !f.cli(&[
            "verify-native-repair",
            "demo",
            "--approve",
            "--plan-sha256",
            &"0".repeat(64)
        ])
        .status
        .success()
    );
    assert!(
        !f.workspace
            .join("artifacts/job-demo/native-repair-run")
            .exists()
    );
    assert!(!f.cli(&["native-repair-status", "demo"]).status.success());
    assert_eq!(journal, f.store.events().unwrap());
}

fn verify_repair(f: &Fixture, prior: &Value) {
    let journal = f.store.events().unwrap();
    let plan = f.cli(&["native-repair-plan", "demo"]);
    assert!(plan.status.success(), "{plan:?}");
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    let digest = plan["plan_sha256"].as_str().unwrap();
    assert_eq!(plan["plan"]["maximum_attempts"], 2);
    assert_eq!(plan["plan"]["expected_diagnostic"], "E0308");
    assert_eq!(
        plan["plan"]["expected_artifact_sha256"],
        prior["artifact_sha256"]
    );
    let run = |approved: bool, hash: &str| {
        let mut args = vec!["verify-native-repair", "demo", "--plan-sha256", hash];
        if approved {
            args.push("--approve");
        }
        f.cli(&args)
    };
    let base = f.workspace.join("artifacts/job-demo/native-repair-run");
    let status = || f.cli(&["native-repair-status", "demo"]);
    assert!(!run(false, digest).status.success());
    assert!(!run(true, &"0".repeat(64)).status.success());
    let lock = f.store.writer().unwrap();
    assert!(!run(true, digest).status.success());
    drop(lock);
    assert!(!base.exists());
    let out = run(true, digest);
    assert!(out.status.success(), "{out:?}");
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["plan"], plan);
    assert_eq!(result["repair"]["diagnostic_code"], "E0308");
    assert_eq!(result["repair"]["first_exit_code"], 101);
    assert_eq!(result["repair"]["second_exit_code"], 0);
    assert_eq!(result["repair"]["attempts"], 2);
    assert_eq!(
        result["fixture"]["artifact_sha256"],
        prior["artifact_sha256"]
    );
    assert_eq!(result["fixture"]["stdout_sha256"], prior["stdout_sha256"]);
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        result
    );
    assert!(!run(true, digest).status.success());
    for name in ["diagnostic.jsonl", "repair-receipt.json", "cleanup.json"] {
        let path = base.join(name);
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, b"changed").unwrap();
        assert!(!status().status.success());
        fs::write(&path, bytes).unwrap();
    }
    let extra = base.join("extra");
    fs::write(&extra, b"inert").unwrap();
    assert!(!status().status.success());
    fs::remove_file(extra).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        result
    );
    assert_eq!(journal, f.store.events().unwrap());
    println!(
        "NATIVE_REPAIR_RESULT {}",
        serde_json::to_string(&result).unwrap()
    );
}

#[test]
fn native_handoff_requires_verified_chain_and_explicit_approval() {
    let f = Fixture::new();
    let plan = prepare_native_fixture(&f);
    let journal = f.store.events().unwrap();
    let digest = plan["plan_sha256"].as_str().unwrap();
    let run = f.cli(&["verify", "demo", "--native-sha256", digest]);
    assert!(!run.status.success());
    let lock = f.store.writer().unwrap();
    assert!(
        !f.cli(&["verify", "demo", "--approve", "--native-sha256", digest])
            .status
            .success()
    );
    drop(lock);
    assert!(
        !f.cli(&[
            "verify",
            "demo",
            "--approve",
            "--native-sha256",
            &"0".repeat(64)
        ])
        .status
        .success()
    );
    assert!(
        !f.cli(&["export", "demo", "--approve", "--native-sha256", digest])
            .status
            .success()
    );
    fs::write(
        f.dir.path().join("benchmark.json"),
        include_bytes!("../../../docs/native-greeting-memory-2026-12-27.json"),
    )
    .unwrap();
    assert!(
        !f.cli(&[
            "native-handoff-plan",
            "demo",
            "--benchmark",
            "benchmark.json"
        ])
        .status
        .success()
    );
    assert!(!f.cli(&["native-handoff-status", "demo"]).status.success());
    let root = f.workspace.join("artifacts/job-demo");
    assert!(!root.join("native-handoff").exists());
    assert!(!root.join("native-fixture-run").exists());
    assert!(!root.join("verified.zip").exists());
    assert_eq!(journal, f.store.events().unwrap());
}

fn verify_native_handoff(f: &Fixture, prior: &Value) {
    let journal = f.store.events().unwrap();
    let benchmark = include_bytes!("../../../docs/native-greeting-memory-2026-12-27.json");
    fs::write(f.dir.path().join("benchmark.json"), benchmark).unwrap();
    let plan = f.cli(&[
        "native-handoff-plan",
        "demo",
        "--benchmark",
        "benchmark.json",
    ]);
    assert!(plan.status.success(), "{plan:?}");
    let plan: Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(plan["manifest"]["state"], "local_native_handoff_only");
    assert_eq!(plan["manifest"]["authority"], "none");
    assert_eq!(
        plan["manifest"]["executable_sha256"],
        prior["artifact_sha256"]
    );
    assert_eq!(plan["manifest"]["files"].as_array().unwrap().len(), 35);
    assert_eq!(plan["manifest"]["benchmark"]["pairs"], 20);
    assert_eq!(
        plan["manifest"]["benchmark"]["medians"]["rust"]["peak_child_rss_kib"],
        1996.0
    );
    assert_eq!(
        plan["manifest"]["benchmark"]["report_sha256"],
        sha256(benchmark)
    );
    let digest = plan["manifest_sha256"].as_str().unwrap();
    let root = f.workspace.join("artifacts/job-demo/native-handoff");
    let export = |approved: bool, hash: &str| {
        let mut args = vec![
            "export",
            "demo",
            "--native-sha256",
            hash,
            "--benchmark",
            "benchmark.json",
        ];
        if approved {
            args.push("--approve");
        }
        f.cli(&args)
    };
    let status = || f.cli(&["native-handoff-status", "demo"]);
    assert!(!export(false, digest).status.success());
    assert!(!export(true, &"0".repeat(64)).status.success());
    let lock = f.store.writer().unwrap();
    assert!(!export(true, digest).status.success());
    drop(lock);
    assert!(!root.exists());
    let benchmark_path = f.dir.path().join("benchmark.json");
    let mut bad: Value = serde_json::from_slice(benchmark).unwrap();
    bad["medians"]["rust"]["elapsed_ns"] = serde_json::json!(1);
    fs::write(&benchmark_path, serde_json::to_vec(&bad).unwrap()).unwrap();
    assert!(!export(true, digest).status.success());
    assert!(!root.exists());
    fs::write(&benchmark_path, benchmark).unwrap();
    let out = export(true, digest);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(serde_json::from_slice::<Value>(&out.stdout).unwrap(), plan);
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        plan
    );
    assert!(!export(true, digest).status.success());
    for entry in plan["manifest"]["files"].as_array().unwrap() {
        let path = root.join(entry["path"].as_str().unwrap());
        let bytes = fs::read(&path).unwrap();
        assert_eq!(entry["bytes"], bytes.len());
        assert_eq!(entry["sha256"], sha256(&bytes));
    }
    for name in [
        "binary/soulforge-greeting-linux-x86_64",
        "repair/diagnostic.jsonl",
        "evidence/package/source.py",
        "handoff-manifest.json",
        "benchmark.json",
    ] {
        let path = root.join(name);
        let original = fs::read(&path).unwrap();
        fs::write(&path, b"changed").unwrap();
        assert!(!status().status.success());
        fs::write(&path, original).unwrap();
    }
    let extra = root.join("repair/extra");
    fs::write(&extra, b"inert").unwrap();
    assert!(!status().status.success());
    fs::remove_file(extra).unwrap();
    let upstream = f
        .workspace
        .join("artifacts/job-demo/native-repair-run/cleanup.json");
    let original = fs::read(&upstream).unwrap();
    fs::write(&upstream, b"changed").unwrap();
    assert!(!status().status.success());
    fs::write(&upstream, original).unwrap();
    assert_eq!(
        serde_json::from_slice::<Value>(&status().stdout).unwrap(),
        plan
    );
    assert_eq!(journal, f.store.events().unwrap());
    assert_eq!(f.store.project().unwrap().state, JobState::Drafted);
    assert!(f.store.project().unwrap().verification.is_none());
    println!("NATIVE_HANDOFF_MANIFEST {}", digest);
}
