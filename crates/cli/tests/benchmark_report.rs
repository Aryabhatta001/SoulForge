use serde_json::{Value, json};
use soulforge_core::{
    init_workspace,
    project::{JobAction, sha256},
    store::JobStore,
};
use std::{fs, path::Path, process::Command};

fn cli(root: &Path, evidence: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args([
            "benchmark-report",
            "demo",
            evidence.to_str().unwrap(),
            "--workspace",
        ])
        .arg(root)
        .output()
        .unwrap()
}
fn setup(root: &Path) -> (JobStore, Value) {
    let source = include_bytes!("../../../verification/greeting.py");
    let input = root.join("input.py");
    fs::write(&input, source).unwrap();
    let store = JobStore::import(root, "demo", &input).unwrap();
    let output = root.join("artifacts/job-demo");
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
    fs::create_dir_all(output.join("draft/src")).unwrap();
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
    drop(writer);
    let evidence = json!({
        "recorded_utc":"2026-12-21T17:30:45Z",
        "fixture_sha256":{"python":sha256(source),"rust":sha256(rust)},
        "docker_server":"linux test",
        "measurements":{
            "python":{"tag":"python:3.13-slim","image_id":format!("sha256:{}", "1".repeat(64)),
                "empty":[{"container_total_ms":10},{"container_total_ms":20},{"container_total_ms":30}],
                "workload":[{"container_total_ms":50,"exec_wall_ms":[2,6]},{"container_total_ms":60,"exec_wall_ms":[4,8]},{"container_total_ms":70,"exec_wall_ms":[6,10]}]},
            "rust":{"tag":"rust:1.90-slim","image_id":format!("sha256:{}", "2".repeat(64)),
                "empty":[{"container_total_ms":10},{"container_total_ms":20},{"container_total_ms":30}],
                "workload":[{"container_total_ms":60,"exec_wall_ms":[1,3],"compile_wall_ms":40},
                    {"container_total_ms":70,"exec_wall_ms":[2,4],"compile_wall_ms":50},
                    {"container_total_ms":80,"exec_wall_ms":[3,5],"compile_wall_ms":60}]}
        },
        "qualification":"synthetic measurements, not measured speed"
    });
    (store, evidence)
}
#[test]
fn report_binds_to_committed_verification_and_preserves_state() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("workspace");
    init_workspace(&root).unwrap();
    let (store, mut evidence) = setup(&root);
    let path = root.join("baseline.json");
    fs::write(&path, serde_json::to_vec(&evidence).unwrap()).unwrap();
    assert_eq!(cli(&root, &path).status.code(), Some(1));
    let writer = store.writer().unwrap();
    writer.start(JobAction::Verify).unwrap();
    let report = json!({"status":"passed","images":["python:3.13-slim","rust:1.90-slim"],
        "source_sha256":evidence["fixture_sha256"]["python"],
        "rust_sha256":evidence["fixture_sha256"]["rust"],
        "stdout_sha256":sha256(b"Hello, SoulForge!\n"),
        "python_container_ms":1.0,"rust_build_and_run_container_ms":2.0});
    writer
        .complete(JobAction::Verify, &serde_json::to_vec(&report).unwrap())
        .unwrap();
    drop(writer);
    let before = store.events().unwrap();
    let stdout = cli(&root, &path);
    assert!(stdout.status.success(), "{stdout:?}");
    let result: Value = serde_json::from_slice(&stdout.stdout).unwrap();
    assert_eq!(result["revision"], 7);
    assert_eq!(result["python"]["empty_container"]["median_ms"], 20.0);
    assert_eq!(result["python"]["subsequent_commands"]["median_ms"], 8.0);
    assert_eq!(result["rust"]["compilation"]["median_ms"], 50.0);
    assert_eq!(result["evidence_sha256"], sha256(&fs::read(&path).unwrap()));
    assert!(result["python"]["compilation"].is_null());
    let mut incomplete = evidence.clone();
    incomplete["measurements"]["python"]["workload"]
        .as_array_mut()
        .unwrap()
        .pop();
    fs::write(&path, serde_json::to_vec(&incomplete).unwrap()).unwrap();
    assert_eq!(cli(&root, &path).status.code(), Some(1));
    let mut no_compile = evidence.clone();
    no_compile["measurements"]["rust"]["workload"][0]
        .as_object_mut()
        .unwrap()
        .remove("compile_wall_ms");
    fs::write(&path, serde_json::to_vec(&no_compile).unwrap()).unwrap();
    assert_eq!(cli(&root, &path).status.code(), Some(1));
    let mut zero = evidence.clone();
    zero["measurements"]["python"]["empty"][0]["container_total_ms"] = json!(0);
    fs::write(&path, serde_json::to_vec(&zero).unwrap()).unwrap();
    assert_eq!(cli(&root, &path).status.code(), Some(1));
    evidence["fixture_sha256"]["rust"] = json!("3".repeat(64));
    fs::write(&path, serde_json::to_vec(&evidence).unwrap()).unwrap();
    assert_eq!(cli(&root, &path).status.code(), Some(1));
    assert_eq!(before, store.events().unwrap());
}

fn review_cli(root: &Path) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_soulforge"))
        .current_dir(root)
        .env("PATH", "")
        .args(["review-plan", "demo", "--workspace"])
        .arg(root)
        .output()
        .unwrap()
}

#[test]
fn review_plan_reports_committed_draft_and_verification_separately() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("workspace");
    init_workspace(&root).unwrap();
    let (store, evidence) = setup(&root);
    let draft_before = store.events().unwrap();
    let draft = review_cli(&root);
    assert!(draft.status.success(), "{draft:?}");
    let plan: Value = serde_json::from_slice(&draft.stdout).unwrap();
    assert_eq!(plan["state"], "drafted");
    assert_eq!(plan["revision"], 5);
    assert_eq!(plan["behavior"]["stdout"], "Hello, SoulForge!\n");
    assert_eq!(plan["behavior"]["evidence"][0]["line"], 6);
    assert_eq!(
        plan["expected_stdout_sha256"],
        sha256(b"Hello, SoulForge!\n")
    );
    assert!(plan["prior_verification"].is_null());
    assert_eq!(plan["artifacts"].as_array().unwrap().len(), 4);
    assert_eq!(draft_before, store.events().unwrap());

    let writer = store.writer().unwrap();
    assert_eq!(review_cli(&root).status.code(), Some(1));
    writer.start(JobAction::Verify).unwrap();
    assert_eq!(review_cli(&root).status.code(), Some(1));
    let report = json!({"status":"passed","images":["python:3.13-slim","rust:1.90-slim"],
        "source_sha256":evidence["fixture_sha256"]["python"],
        "rust_sha256":evidence["fixture_sha256"]["rust"],
        "stdout_sha256":sha256(b"Hello, SoulForge!\n"),
        "python_container_ms":1.0,"rust_build_and_run_container_ms":2.0});
    writer
        .complete(JobAction::Verify, &serde_json::to_vec(&report).unwrap())
        .unwrap();
    drop(writer);
    let verified_before = store.events().unwrap();
    let verified = review_cli(&root);
    assert!(verified.status.success(), "{verified:?}");
    let plan: Value = serde_json::from_slice(&verified.stdout).unwrap();
    assert_eq!(plan["state"], "verified");
    assert_eq!(plan["revision"], 7);
    assert_eq!(
        plan["prior_verification"]["stdout_sha256"],
        plan["expected_stdout_sha256"]
    );
    assert_eq!(verified_before, store.events().unwrap());
}

#[test]
fn resource_evidence_pairs_bind_and_preserve_job_while_recording_exact_raw_bytes() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("workspace");
    init_workspace(&root).unwrap();
    let (store, timing) = setup(&root);
    let writer = store.writer().unwrap();
    writer.start(JobAction::Verify).unwrap();
    let verified = json!({"status":"passed","images":["python:3.13-slim","rust:1.90-slim"],"source_sha256":timing["fixture_sha256"]["python"],"rust_sha256":timing["fixture_sha256"]["rust"],"stdout_sha256":sha256(b"Hello, SoulForge!\n"),"python_container_ms":1.0,"rust_build_and_run_container_ms":2.0});
    writer
        .complete(JobAction::Verify, &serde_json::to_vec(&verified).unwrap())
        .unwrap();
    drop(writer);
    let prior = store.events().unwrap();
    let mut pairs = Vec::new();
    for (i, mode) in ["warm", "cold"].into_iter().enumerate() {
        for trial in 0..3 {
            let run = |side, peak| json!({"run_id":format!("{:032x}",1+i*6+trial*2+side),"startup_ms":5,"footprint_bytes":1000,"samples":[{"elapsed_ms":0,"private_bytes":10,"working_set_bytes":20,"cpu_ms":0,"process_count":1},{"elapsed_ms":10,"private_bytes":peak,"working_set_bytes":80,"cpu_ms":4,"process_count":2}]});
            pairs
                .push(json!({"mode":mode,"original":run(0,100+trial),"candidate":run(1,90+trial)}));
        }
    }
    let raw = json!({"version":"1","job_id":"demo","revision":7,"source_sha256":verified["source_sha256"],"rust_sha256":verified["rust_sha256"],"stdout_sha256":verified["stdout_sha256"],"whole_process_tree":true,"hardware":"fixture host","os":"fixture OS","power_mode":"fixture","workload":"greeting","sampler_version":"fixture-1","workload_sha256":sha256(b"fixture workload"),"environment_sha256":sha256(b"fixture environment"),"toolchain_id":"fixture toolchain","pairs":pairs});
    let path = root.join("resources.json");
    let bytes = serde_json::to_vec(&raw).unwrap();
    fs::write(&path, &bytes).unwrap();
    let call = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(&root)
            .env("PATH", "")
            .args(args)
            .arg("--workspace")
            .arg(&root)
            .output()
            .unwrap()
    };
    let result = call(&["resource-report", "demo", "resources.json"]);
    assert!(result.status.success(), "{result:?}");
    let report: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(
        report["modes"][0]["original"]["peak_private_bytes"]["median"],
        101.0
    );
    assert_eq!(
        report["modes"][0]["candidate"]["peak_private_bytes"]["median"],
        91.0
    );
    assert_eq!(
        report["modes"][1]["candidate"]["peak_process_count"]["median"],
        2.0
    );
    let compared = call(&["resource-compare", "demo", "resources.json"]);
    assert!(compared.status.success(), "{compared:?}");
    let compared: Value = serde_json::from_slice(&compared.stdout).unwrap();
    assert_eq!(compared["authority"], "none");
    assert_eq!(compared["evidence_sha256"], sha256(&bytes));
    assert_eq!(compared["modes"][0]["peak_private_bytes"]["median"], -10.0);
    assert_eq!(
        compared["modes"][0]["peak_private_bytes"]["candidate_lower"],
        3
    );
    assert_eq!(compared["modes"][1]["startup_ms"]["equal"], 3);
    assert_eq!(
        compared["modes"][0]["original_candidate_run_ids"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    let mut varied = raw.clone();
    varied["pairs"][0]["candidate"]["samples"][1]["private_bytes"] = json!(120);
    varied["pairs"][1]["candidate"]["samples"][1]["private_bytes"] = json!(101);
    fs::write(&path, serde_json::to_vec(&varied).unwrap()).unwrap();
    let compared = call(&["resource-compare", "demo", "resources.json"]);
    assert!(compared.status.success(), "{compared:?}");
    let compared: Value = serde_json::from_slice(&compared.stdout).unwrap();
    assert_eq!(
        compared["modes"][0]["peak_private_bytes"],
        json!({"count":3,"candidate_lower":1,"equal":1,"candidate_higher":1,"min":-10,"median":0.0,"max":20})
    );
    assert_eq!(compared["modes"][1]["peak_private_bytes"]["median"], -10.0);
    fs::write(&path, &bytes).unwrap();
    let digest = sha256(&bytes);
    let args = [
        "record-resource",
        "demo",
        "resources.json",
        "--revision",
        "7",
        "--evidence-sha256",
        &digest,
    ];
    assert!(!call(&args).status.success());
    let mut approved = args.to_vec();
    approved.push("--approve");
    assert!(call(&approved).status.success());
    assert!(call(&approved).status.success());
    let stored = root
        .join("projects/job-demo/.soulforge/metrics")
        .join(format!("resource-{digest}.json"));
    assert_eq!(fs::read(&stored).unwrap(), bytes);
    let result = call(&["recorded-resource", "demo", &digest]);
    assert!(result.status.success());
    assert_eq!(prior, store.events().unwrap());
    let mut other = raw.clone();
    other["pairs"][0]["original"]["run_id"] = other["pairs"][0]["candidate"]["run_id"].clone();
    fs::write(&path, serde_json::to_vec(&other).unwrap()).unwrap();
    assert!(
        !call(&["resource-report", "demo", "resources.json"])
            .status
            .success()
    );
    assert!(
        !call(&["resource-compare", "demo", "resources.json"])
            .status
            .success()
    );
    assert_eq!(prior, store.events().unwrap());
}

#[test]
fn experience_proposals_are_project_scoped_durable_revocable_and_never_promoted() {
    let folder = tempfile::tempdir().unwrap();
    let root = folder.path().join("workspace");
    init_workspace(&root).unwrap();
    let (store, timing) = setup(&root);
    let writer = store.writer().unwrap();
    writer.start(JobAction::Verify).unwrap();
    let verified = json!({"status":"passed","images":["python:3.13-slim","rust:1.90-slim"],"source_sha256":timing["fixture_sha256"]["python"],"rust_sha256":timing["fixture_sha256"]["rust"],"stdout_sha256":sha256(b"Hello, SoulForge!\n"),"python_container_ms":1.0,"rust_build_and_run_container_ms":2.0});
    writer
        .complete(JobAction::Verify, &serde_json::to_vec(&verified).unwrap())
        .unwrap();
    drop(writer);
    let prior = store.events().unwrap();
    let event_hash =
        sha256(&fs::read(root.join("projects/job-demo/.soulforge/events/00000007.json")).unwrap());
    let id = "0123456789abcdef0123456789abcdef";
    let expires = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64
        + 3_600_000;
    let proposal = json!({"version":"1","job_id":"demo","revision":7,"source_sha256":verified["source_sha256"],"rust_sha256":verified["rust_sha256"],"verified_stdout_sha256":verified["stdout_sha256"],"verification_revision":7,"evidence_sha256":event_hash,"event_id":"1123456789abcdef0123456789abcdef","lesson_id":id,"strategy_version":"fixture_v1","kind":"preserve_verified_output","expires_at_ms":expires});
    let bytes = serde_json::to_vec(&proposal).unwrap();
    let digest = sha256(&bytes);
    let path = root.join("proposal.json");
    fs::write(&path, &bytes).unwrap();
    let call = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_soulforge"))
            .current_dir(&root)
            .env("PATH", "")
            .args(args)
            .arg("--workspace")
            .arg(&root)
            .output()
            .unwrap()
    };
    let args = [
        "record-lesson",
        "demo",
        "proposal.json",
        "--revision",
        "7",
        "--proposal-sha256",
        &digest,
    ];
    assert!(!call(&args).status.success());
    let mut approved = args.to_vec();
    approved.push("--approve");
    assert!(call(&approved).status.success());
    assert!(call(&approved).status.success());
    let result = call(&["list-lessons", "demo"]);
    assert!(result.status.success(), "{result:?}");
    let result: Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(result["authority"], "none");
    assert_eq!(result["proposals"].as_array().unwrap().len(), 1);
    assert_eq!(result["proposals"][0]["status"], "proposed");
    let input = root.join("input.py");
    let other = JobStore::import(&root, "other", &input).unwrap();
    let result = call(&["list-lessons", "other"]);
    assert!(result.status.success());
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap()["proposals"],
        json!([])
    );
    let experiment_id = "2223456789abcdef0123456789abcdef";
    let experiment = json!({"version":"1","job_id":"demo","revision":7,"experiment_id":experiment_id,"lesson_id":id,"lesson_sha256":digest,"current_strategy":"fixture_v1","candidate_strategy":"fixture_v2","rollback_target":"fixture_v1","held_out_fixture_sha256":[sha256(b"held-out fixture A"),sha256(b"held-out fixture B")],"metric":"peak_private_bytes","minimum_improvement_bps":500,"max_regression_bps":100});
    let experiment_bytes = serde_json::to_vec(&experiment).unwrap();
    let experiment_digest = sha256(&experiment_bytes);
    fs::write(root.join("experiment.json"), &experiment_bytes).unwrap();
    let args = [
        "record-experiment",
        "demo",
        "experiment.json",
        "--revision",
        "7",
        "--proposal-sha256",
        &experiment_digest,
    ];
    assert!(!call(&args).status.success());
    let mut approved = args.to_vec();
    approved.push("--approve");
    assert!(call(&approved).status.success());
    assert!(call(&approved).status.success());
    let experiments = call(&["list-experiments", "demo"]);
    let experiments: Value = serde_json::from_slice(&experiments.stdout).unwrap();
    assert_eq!(experiments["authority"], "none");
    assert_eq!(experiments["experiments"][0]["status"], "proposed");
    assert_eq!(
        experiments["experiments"][0]["rollback_target"],
        "fixture_v1"
    );
    let mut conflict = proposal.clone();
    conflict["kind"] = json!("review_before_retry");
    let conflict = serde_json::to_vec(&conflict).unwrap();
    fs::write(&path, &conflict).unwrap();
    assert!(
        !call(&[
            "record-lesson",
            "demo",
            "proposal.json",
            "--revision",
            "7",
            "--proposal-sha256",
            &sha256(&conflict),
            "--approve"
        ])
        .status
        .success()
    );
    assert!(
        call(&[
            "revoke-lesson",
            "demo",
            id,
            "--proposal-sha256",
            &digest,
            "--approve"
        ])
        .status
        .success()
    );
    let result = call(&["list-lessons", "demo"]);
    assert_eq!(
        serde_json::from_slice::<Value>(&result.stdout).unwrap()["proposals"][0]["status"],
        "revoked"
    );
    assert_eq!(
        fs::read(
            root.join("projects/job-demo/.soulforge/experience")
                .join(format!("lesson-{id}-{digest}.json"))
        )
        .unwrap(),
        bytes
    );
    let stale = call(&["list-experiments", "demo"]);
    assert_eq!(
        serde_json::from_slice::<Value>(&stale.stdout).unwrap()["experiments"][0]["status"],
        "stale"
    );
    assert!(
        call(&[
            "withdraw-experiment",
            "demo",
            experiment_id,
            "--proposal-sha256",
            &experiment_digest,
            "--approve"
        ])
        .status
        .success()
    );
    let withdrawn = call(&["list-experiments", "demo"]);
    assert_eq!(
        serde_json::from_slice::<Value>(&withdrawn.stdout).unwrap()["experiments"][0]["status"],
        "withdrawn"
    );
    assert_eq!(prior, store.events().unwrap());
    assert_eq!(other.project().unwrap().revision, 1);
}
