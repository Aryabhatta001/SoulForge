use serde_json::{Value, json};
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
const CARGO: &[u8]=b"[package]\nname = \"reconstruction\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[workspace]\n";
struct Job {
    temp: tempfile::TempDir,
    workspace: PathBuf,
    store: JobStore,
    id: String,
}
impl Job {
    fn imported(id: &str, source: &[u8]) -> Self {
        let temp = tempfile::tempdir().unwrap();
        let workspace = temp.path().join("workspace");
        init_workspace(&workspace).unwrap();
        let input = temp.path().join("source.py");
        fs::write(&input, source).unwrap();
        let store = JobStore::import(&workspace, id, &input).unwrap();
        Self {
            temp,
            workspace,
            store,
            id: id.into(),
        }
    }
    fn output(&self) -> PathBuf {
        self.workspace
            .join("artifacts")
            .join(format!("job-{}", self.id))
    }
    fn original(&self) -> PathBuf {
        self.workspace
            .join("projects")
            .join(format!("job-{}", self.id))
            .join("source.py")
    }
    fn cli(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(self.temp.path())
            .env("PATH", "")
            .args(args)
            .output()
            .unwrap()
    }
    fn json(&self, args: &[&str]) -> Value {
        let out = self.cli(args);
        assert!(out.status.success(), "{args:?}: {out:?}");
        serde_json::from_slice(&out.stdout).unwrap()
    }
    fn synthetic_draft(id: &str, source: &[u8], rust: &[u8], stdout: &str) -> Self {
        let f = Self::imported(id, source);
        let writer = f.store.writer().unwrap();
        writer.start(JobAction::Analyze).unwrap();
        fs::create_dir(f.output()).unwrap();
        let job: Value =
            serde_json::from_slice(&fs::read(f.store.manifest_path()).unwrap()).unwrap();
        fs::write(
            f.output().join("analysis.json"),
            serde_json::to_vec(&json!({"job":job,"sha256":sha256(source),"symbols":[]})).unwrap(),
        )
        .unwrap();
        writer.complete(JobAction::Analyze, b"").unwrap();
        writer.start(JobAction::Draft).unwrap();
        let draft = f.output().join("draft");
        fs::create_dir(&draft).unwrap();
        fs::create_dir(draft.join("src")).unwrap();
        fs::write(draft.join("Cargo.toml"), CARGO).unwrap();
        fs::write(draft.join("src/main.rs"), rust).unwrap();
        fs::write(draft.join("contract.json"),serde_json::to_vec(&json!({"version":"1","target":"linux-utf8","stdout":stdout,"stderr":"","exit_code":0,
            "source_sha256":sha256(source),"rust_sha256":sha256(rust),"evidence":[{"line":1,"stdout":stdout}]})).unwrap()).unwrap();
        writer.complete(JobAction::Draft, b"").unwrap();
        drop(writer);
        f
    }
    fn actual_static_draft(id: &str, source: &[u8]) -> Self {
        let f = Self::imported(id, source);
        let python = std::env::var_os("SOULFORGE_DIFFERENTIAL_TEST_PYTHON")
            .expect("explicit local Python 3.13 path");
        assert!(std::path::Path::new(&python).is_absolute());
        let worker = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../intelligence/worker.py");
        let writer = f.store.writer().unwrap();
        for (name, action) in [("analyze", JobAction::Analyze), ("draft", JobAction::Draft)] {
            writer.start(action).unwrap();
            let out = Command::new(&python)
                .args(["-I", "-B", "-X", "utf8"])
                .arg(&worker)
                .args([name, &f.id, "--workspace"])
                .arg(&f.workspace)
                .output()
                .unwrap();
            assert!(out.status.success(), "{name}: {out:?}");
            writer.complete(action, &out.stdout).unwrap();
        }
        drop(writer);
        f
    }
}

#[test]
fn general_plan_is_job_and_output_bound_and_approval_is_required() {
    let a = Job::synthetic_draft(
        "alt",
        b"print('Alt')\n",
        b"fn main(){println!(\"Alt\");}\n",
        "Alt\n",
    );
    let b = Job::synthetic_draft(
        "other",
        b"print('Other')\n",
        b"fn main(){println!(\"Other\");}\n",
        "Other\n",
    );
    let journal = a.store.events().unwrap();
    let plan = a.json(&["differential-plan", "alt"]);
    let digest = plan["plan_sha256"].as_str().unwrap();
    assert_eq!(plan["plan"]["job_id"], "alt");
    assert_eq!(plan["plan"]["expected_stdout_sha256"], sha256(b"Alt\n"));
    assert_ne!(
        plan["plan_sha256"],
        b.json(&["differential-plan", "other"])["plan_sha256"]
    );
    assert!(
        !a.cli(&["verify", "alt", "--differential-sha256", digest])
            .status
            .success()
    );
    assert!(
        !a.cli(&[
            "verify",
            "alt",
            "--approve",
            "--differential-sha256",
            &"0".repeat(64)
        ])
        .status
        .success()
    );
    let lock = a.store.writer().unwrap();
    assert!(
        !a.cli(&[
            "verify",
            "alt",
            "--approve",
            "--differential-sha256",
            digest
        ])
        .status
        .success()
    );
    drop(lock);
    assert!(!a.output().join("differential-run").exists());
    assert!(
        !a.cli(&[
            "export",
            "alt",
            "--approve",
            "--differential-sha256",
            digest
        ])
        .status
        .success()
    );
    assert!(!a.output().join("differential-export").exists());
    let extra = a.output().join("draft/build.rs");
    fs::write(&extra, b"not executed").unwrap();
    assert!(!a.cli(&["differential-plan", "alt"]).status.success());
    assert!(
        !a.cli(&[
            "verify",
            "alt",
            "--approve",
            "--differential-sha256",
            digest
        ])
        .status
        .success()
    );
    assert_eq!(fs::read(&extra).unwrap(), b"not executed");
    fs::remove_file(extra).unwrap();
    let source = fs::read(a.original()).unwrap();
    fs::write(a.original(), b"print('changed')\n").unwrap();
    assert!(!a.cli(&["differential-plan", "alt"]).status.success());
    fs::write(a.original(), source).unwrap();
    assert_eq!(a.store.events().unwrap(), journal);
}

#[test]
#[ignore = "explicit synthetic CLI differential execution in pinned locally cached Docker"]
fn different_supported_programs_verify_and_export_with_exact_evidence() {
    assert_eq!(
        std::env::var("SOULFORGE_DIFFERENTIAL_TEST").as_deref(),
        Ok("1")
    );
    for (id,source,expected) in [
        ("wordpair",b"print('Alpha', 'Beta')\n".as_slice(),b"Alpha Beta\n".as_slice()),
        ("compose","def combine(first, second):\n    return second + ' :: ' + first\nprint(combine('left', 'right'))\nprint('第二行')\n".as_bytes(),"right :: left\n第二行\n".as_bytes()),
    ] {
        let f=Job::actual_static_draft(id,source);
        let journal=f.store.events().unwrap();
        let original=fs::read(f.original()).unwrap();
        let plan=f.json(&["differential-plan",id]);
        let digest=plan["plan_sha256"].as_str().unwrap();
        let result=f.json(&["verify",id,"--approve","--differential-sha256",digest]);
        assert_eq!(result["python"]["stdout_sha256"],sha256(expected));
        assert_eq!(result["rust"]["stdout_sha256"],sha256(expected));
        assert_ne!(result["python"]["container_id"],result["rust"]["container_id"]);
        assert_eq!(result,f.json(&["differential-status",id]));
        let export=f.json(&["differential-export-plan",id]);
        let export_digest=export["manifest_sha256"].as_str().unwrap();
        assert!(!f.cli(&["export",id,"--differential-sha256",export_digest]).status.success());
        assert!(!f.cli(&["export",id,"--approve","--differential-sha256",&"0".repeat(64)]).status.success());
        let lock=f.store.writer().unwrap();
        assert!(!f.cli(&["export",id,"--approve","--differential-sha256",export_digest]).status.success());
        drop(lock);
        assert_eq!(export,f.json(&["export",id,"--approve","--differential-sha256",export_digest]));
        assert_eq!(export,f.json(&["differential-export-status",id]));
        assert!(!f.cli(&["export",id,"--approve","--differential-sha256",export_digest]).status.success());
        let root=f.output().join("differential-export");
        let entries=export["manifest"]["files"].as_array().unwrap();
        assert_eq!(entries.len(),23);
        for entry in entries{
            let bytes=fs::read(root.join(entry["path"].as_str().unwrap())).unwrap();
            assert_eq!(entry["sha256"],sha256(&bytes));
            assert_eq!(entry["bytes"],bytes.len());
        }
        for name in ["run/rust/artifact.json","run/rust/reconstruction-linux-x86_64","run/python/stdout.bin","inputs/source.py","manifest.json"]{
            let path=root.join(name);
            let bytes=fs::read(&path).unwrap();
            fs::write(&path,b"tampered").unwrap();
            assert!(!f.cli(&["differential-export-status",id]).status.success());
            fs::write(&path,bytes).unwrap();
        }
        let origin=f.output().join("differential-run/python/cleanup.json");
        let bytes=fs::read(&origin).unwrap();
        fs::write(&origin,b"tampered").unwrap();
        assert!(!f.cli(&["differential-status",id]).status.success());
        assert!(!f.cli(&["differential-export-status",id]).status.success());
        fs::write(&origin,bytes).unwrap();
        assert_eq!(export,f.json(&["differential-export-status",id]));
        assert_eq!(journal,f.store.events().unwrap());
        assert_eq!(f.store.project().unwrap().state,JobState::Drafted);
        assert_eq!(fs::read(f.original()).unwrap(),original);
        println!("DIFFERENTIAL {} {} {}",id,serde_json::to_string(&result).unwrap(),export_digest);
    }
}

#[test]
#[ignore = "explicit inert mismatch fixtures in pinned local Docker"]
fn differential_mismatches_never_publish_a_result_or_export() {
    assert_eq!(
        std::env::var("SOULFORGE_DIFFERENTIAL_TEST").as_deref(),
        Ok("1")
    );
    for (id, source, rust, expected, rust_started) in [
        (
            "wrong-original",
            b"print('actual')\n".as_slice(),
            b"fn main(){println!(\"expected\");}\n".as_slice(),
            "expected\n",
            false,
        ),
        (
            "wrong-rust",
            b"print('expected')\n".as_slice(),
            b"fn main(){println!(\"different\");}\n".as_slice(),
            "expected\n",
            true,
        ),
    ] {
        let job = Job::synthetic_draft(id, source, rust, expected);
        let journal = job.store.events().unwrap();
        let plan = job.json(&["differential-plan", id]);
        let digest = plan["plan_sha256"].as_str().unwrap();
        assert!(
            !job.cli(&["verify", id, "--approve", "--differential-sha256", digest])
                .status
                .success()
        );
        let root = job.output().join("differential-run");
        assert!(root.join("python/cleanup.json").is_file());
        assert_eq!(root.join("rust").exists(), rust_started);
        if rust_started {
            assert!(root.join("rust/cleanup.json").is_file());
        }
        assert!(!root.join("result.json").exists());
        assert!(!job.cli(&["differential-status", id]).status.success());
        assert!(
            !job.cli(&["export", id, "--approve", "--differential-sha256", digest])
                .status
                .success()
        );
        assert!(!job.output().join("differential-export").exists());
        assert_eq!(journal, job.store.events().unwrap());
        println!("DIFFERENTIAL_MISMATCH_REFUSED {id}");
    }
}
