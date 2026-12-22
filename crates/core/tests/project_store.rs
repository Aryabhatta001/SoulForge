use serde_json::{Value, json};
use soulforge_core::{
    init_workspace,
    project::{
        EventData, JobAction, JobEvent, JobState, Project, ProjectIr, SourceSnapshot, sha256,
    },
    store::{JobStore, MAX_EVENTS},
};
use std::{
    fs,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

struct Fixture {
    _directory: TempDir,
    root: PathBuf,
    input: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let fixture = Self::legacy();
        // Remove only the two regular files and empty legacy directory created here.
        fs::remove_file(fixture.project().join("source.py")).unwrap();
        fs::remove_file(fixture.project().join("job.json")).unwrap();
        fs::remove_dir(fixture.project()).unwrap();
        JobStore::import(&fixture.root, "demo", &fixture.input).unwrap();
        fixture
    }

    fn legacy() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path().join("work");
        let input = directory.path().join("input.py");
        init_workspace(&root).unwrap();
        fs::write(&input, include_bytes!("../../../verification/greeting.py")).unwrap();
        let fixture = Self {
            _directory: directory,
            root,
            input,
        };
        fs::create_dir(fixture.project()).unwrap();
        fs::copy(&fixture.input, fixture.project().join("source.py")).unwrap();
        fs::write(
            fixture.project().join("job.json"),
            include_bytes!("../../../schemas/example.json"),
        )
        .unwrap();
        fixture
    }

    fn project(&self) -> PathBuf {
        self.root.join("projects/job-demo")
    }
    fn output(&self) -> PathBuf {
        self.root.join("artifacts/job-demo")
    }
    fn journal(&self) -> PathBuf {
        self.project().join(".soulforge/events")
    }
    fn store(&self) -> JobStore {
        JobStore::open(&self.root, "demo").unwrap()
    }

    fn write_analysis(&self) {
        fs::create_dir(self.output()).unwrap();
        fs::write(
            self.output().join("analysis.json"),
            include_bytes!("../../../schemas/analysis.json"),
        )
        .unwrap();
    }

    fn analyze(&self) {
        let writer = self.store().writer().unwrap();
        writer.start(JobAction::Analyze).unwrap();
        self.write_analysis();
        writer
            .complete(JobAction::Analyze, b"analysis.json")
            .unwrap();
    }

    fn write_draft(&self) {
        fs::create_dir(self.output().join("draft")).unwrap();
        fs::create_dir(self.output().join("draft/src")).unwrap();
        let rust = b"fn main() { println!(\"Hello, SoulForge!\"); }\n";
        let mut contract: Value =
            serde_json::from_slice(include_bytes!("../../../schemas/contract.json")).unwrap();
        contract["rust_sha256"] = json!(sha256(rust));
        fs::write(self.output().join("draft/src/main.rs"), rust).unwrap();
        fs::write(
            self.output().join("draft/Cargo.toml"),
            b"[package]\nname=\"fixture\"\nversion=\"0.1.0\"\n",
        )
        .unwrap();
        fs::write(
            self.output().join("draft/contract.json"),
            serde_json::to_vec(&contract).unwrap(),
        )
        .unwrap();
    }

    fn draft(&self) {
        let writer = self.store().writer().unwrap();
        writer.start(JobAction::Draft).unwrap();
        self.write_draft();
        writer.complete(JobAction::Draft, b"draft").unwrap();
    }

    fn report(&self) -> Value {
        let contract: Value =
            serde_json::from_slice(&fs::read(self.output().join("draft/contract.json")).unwrap())
                .unwrap();
        json!({"status":"passed", "images":["python:3.13-slim","rust:1.90-slim"],
            "source_sha256":contract["source_sha256"], "rust_sha256":contract["rust_sha256"],
            "stdout_sha256":sha256(b"Hello, SoulForge!\n"), "python_container_ms":1.0,
            "rust_build_and_run_container_ms":2.0})
    }
}

#[test]
fn imports_snapshot_bytes_and_never_overwrites_a_job() {
    let fixture = Fixture::new();
    let original = fs::read(&fixture.input).unwrap();
    fs::write(&fixture.input, b"changed outside the workspace").unwrap();
    let project = fixture.store().project().unwrap();
    assert_eq!(project.source.sha256, sha256(&original));
    assert_eq!(project.state, JobState::Imported);
    assert_eq!(project.revision, 1);
    assert!(JobStore::import(&fixture.root, "demo", &fixture.input).is_err());
    assert_eq!(
        fs::read(fixture.project().join("source.py")).unwrap(),
        original
    );
    for id in ["../escape", "Upper", "bad/id"] {
        assert!(JobStore::import(&fixture.root, id, &fixture.input).is_err());
    }
}

#[test]
fn import_rejects_invalid_encoding_and_oversized_input_before_reservation() {
    let fixture = Fixture::new();
    fs::write(&fixture.input, [0xff]).unwrap();
    assert!(JobStore::import(&fixture.root, "encoding", &fixture.input).is_err());
    assert!(!fixture.root.join("projects/job-encoding").exists());
    fs::write(&fixture.input, vec![b' '; 1024 * 1024 + 1]).unwrap();
    assert!(JobStore::import(&fixture.root, "large", &fixture.input).is_err());
    assert!(!fixture.root.join("projects/job-large").exists());
}

#[test]
fn workflow_replays_after_every_command_and_export_remains_terminal() {
    let fixture = Fixture::new();
    fixture.analyze();
    let analyzed = fixture.store().project().unwrap();
    assert_eq!(analyzed.state, JobState::Analyzed);
    assert_eq!(analyzed.ir.unwrap().symbols[0].name, "greet");
    fixture.draft();
    assert_eq!(fixture.store().project().unwrap().state, JobState::Drafted);
    {
        let writer = fixture.store().writer().unwrap();
        writer.start(JobAction::Verify).unwrap();
        writer
            .complete(
                JobAction::Verify,
                &serde_json::to_vec(&fixture.report()).unwrap(),
            )
            .unwrap();
    }
    assert_eq!(fixture.store().project().unwrap().state, JobState::Verified);
    {
        let writer = fixture.store().writer().unwrap();
        writer.start(JobAction::Export).unwrap();
        // A fake worker result tests lifecycle persistence, not ZIP conformance.
        fs::write(
            fixture.output().join("verified.zip"),
            b"fake worker artifact",
        )
        .unwrap();
        writer.complete(JobAction::Export, b"verified.zip").unwrap();
    }
    let exported = fixture.store().project().unwrap();
    assert_eq!(exported.state, JobState::Exported);
    assert_eq!(exported.revision, 9);
    assert_eq!(exported.artifacts.len(), 5);
    let writer = fixture.store().writer().unwrap();
    assert!(writer.start(JobAction::Export).is_err());
    writer.start(JobAction::Verify).unwrap();
    writer
        .complete(
            JobAction::Verify,
            &serde_json::to_vec(&fixture.report()).unwrap(),
        )
        .unwrap();
    assert_eq!(fixture.store().project().unwrap().state, JobState::Exported);
    assert_eq!(fixture.store().events().unwrap().len(), 11);
}

#[test]
fn failed_and_forged_results_do_not_advance_state() {
    let fixture = Fixture::new();
    fixture.analyze();
    fixture.draft();
    let before = fixture.store().project().unwrap();
    let writer = fixture.store().writer().unwrap();
    writer.start(JobAction::Verify).unwrap();
    let mut report = fixture.report();
    report["stdout_sha256"] = json!("0".repeat(64));
    assert!(
        writer
            .complete(JobAction::Verify, &serde_json::to_vec(&report).unwrap())
            .is_err()
    );
    writer
        .fail(JobAction::Verify, "untrusted output mismatch")
        .unwrap();
    let after = fixture.store().project().unwrap();
    assert_eq!(after.state, before.state);
    assert_eq!(after.artifacts, before.artifacts);
    assert!(after.verification.is_none());
    assert_eq!(
        after.last_error.as_deref(),
        Some("untrusted output mismatch")
    );
    assert!(after.active_action.is_none());
    assert!(
        writer
            .complete(
                JobAction::Verify,
                &serde_json::to_vec(&fixture.report()).unwrap()
            )
            .is_err()
    );
}

#[test]
fn source_and_artifact_changes_are_detected_before_a_worker_starts() {
    let fixture = Fixture::new();
    fixture.analyze();
    fs::write(fixture.output().join("analysis.json"), b"{}").unwrap();
    assert!(
        fixture
            .store()
            .project()
            .unwrap_err()
            .to_string()
            .contains("artifact changed")
    );
    let writer = fixture.store().writer().unwrap();
    assert!(writer.start(JobAction::Draft).is_err());
    assert_eq!(fixture.store().events().unwrap().len(), 3);
    fs::write(fixture.project().join("source.py"), b"changed").unwrap();
    assert!(
        fixture
            .store()
            .project()
            .unwrap_err()
            .to_string()
            .contains("source changed")
    );
}

#[test]
fn writers_are_exclusive_but_status_remains_readable() {
    let fixture = Fixture::new();
    let first = fixture.store().writer().unwrap();
    assert_eq!(
        fixture.store().writer().err().unwrap().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(fixture.store().project().unwrap().state, JobState::Imported);
    drop(first);
    assert!(fixture.store().writer().is_ok());
    assert!(!fixture.project().join(".soulforge/lock").exists());
}

#[test]
fn unfinished_actions_survive_restart_and_are_never_reported_as_success() {
    let fixture = Fixture::new();
    {
        let writer = fixture.store().writer().unwrap();
        writer.start(JobAction::Analyze).unwrap();
    }
    let reopened = fixture.store().project().unwrap();
    assert_eq!(reopened.state, JobState::Imported);
    assert_eq!(reopened.active_action, Some(JobAction::Analyze));
    assert!(
        fixture
            .store()
            .writer()
            .unwrap()
            .start(JobAction::Analyze)
            .is_err()
    );
    assert_eq!(fixture.store().events().unwrap().len(), 2);
}

#[test]
fn journal_rejects_corrupt_records_and_ignores_uncommitted_temporary_files() {
    let fixture = Fixture::new();
    fs::write(fixture.journal().join(".pending-interrupted"), b"{partial").unwrap();
    assert_eq!(fixture.store().project().unwrap().revision, 1);
    let first = fixture.journal().join("00000001.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&first).unwrap()).unwrap();
    record["sequence"] = json!(99);
    fs::write(first, serde_json::to_vec(&record).unwrap()).unwrap();
    assert!(
        fixture
            .store()
            .events()
            .unwrap_err()
            .to_string()
            .contains("sequence")
    );
}

#[test]
fn journal_rejects_missing_or_duplicate_fields() {
    let fixture = Fixture::new();
    let record = fixture.journal().join("00000001.json");
    let raw = fs::read_to_string(&record).unwrap();
    fs::write(&record, raw.replacen('{', "{\"sequence\":1,", 1)).unwrap();
    assert!(fixture.store().events().is_err());
    fs::write(&record, raw).unwrap();
    fixture.analyze();
    fs::remove_file(fixture.journal().join("00000002.json")).unwrap();
    assert!(
        fixture
            .store()
            .events()
            .unwrap_err()
            .to_string()
            .contains("contiguous")
    );
}

#[test]
fn older_jobs_adopt_only_valid_static_artifacts_and_never_a_verification_claim() {
    let fixture = Fixture::legacy();
    fixture.write_analysis();
    fixture.write_draft();
    fs::write(
        fixture.output().join("verified.zip"),
        b"unverified legacy archive",
    )
    .unwrap();
    let store = JobStore::adopt(&fixture.root, "demo").unwrap();
    let project = store.project().unwrap();
    assert_eq!(project.state, JobState::Drafted);
    assert!(project.verification.is_none());
    assert_eq!(project.artifacts.len(), 4);
    assert!(matches!(
        store.events().unwrap()[0].event,
        EventData::Adopted { .. }
    ));
    assert!(JobStore::adopt(&fixture.root, "demo").is_err());
    assert!(store.writer().unwrap().start(JobAction::Export).is_err());
}

#[test]
fn repeated_analysis_does_not_overwrite_existing_outputs_or_events() {
    let fixture = Fixture::new();
    fixture.analyze();
    let before = fs::read(fixture.output().join("analysis.json")).unwrap();
    let first_event = fs::read(fixture.journal().join("00000001.json")).unwrap();
    assert!(
        fixture
            .store()
            .writer()
            .unwrap()
            .start(JobAction::Analyze)
            .is_err()
    );
    assert_eq!(
        fs::read(fixture.output().join("analysis.json")).unwrap(),
        before
    );
    assert_eq!(
        fs::read(fixture.journal().join("00000001.json")).unwrap(),
        first_event
    );
    assert_eq!(fixture.store().events().unwrap().len(), 3);
}

#[test]
fn event_capacity_reserves_room_for_both_start_and_finish() {
    let fixture = Fixture::new();
    let mut events = fixture.store().events().unwrap();
    while events.len() + 2 <= MAX_EVENTS {
        for event in [
            EventData::Started {
                action: JobAction::Analyze,
            },
            EventData::Failed {
                action: JobAction::Analyze,
                message: "fixture failure".into(),
            },
        ] {
            let entry = JobEvent {
                version: "1".into(),
                sequence: events.len() as u64 + 1,
                timestamp_ms: 1,
                job_id: "demo".into(),
                event,
            };
            fs::write(
                fixture
                    .journal()
                    .join(format!("{:08}.json", entry.sequence)),
                serde_json::to_vec(&entry).unwrap(),
            )
            .unwrap();
            events.push(entry);
        }
    }
    assert_eq!(events.len(), MAX_EVENTS - 1);
    assert!(
        fixture
            .store()
            .writer()
            .unwrap()
            .start(JobAction::Analyze)
            .is_err()
    );
    assert!(fixture.store().project().unwrap().active_action.is_none());
}

#[test]
fn concurrent_imports_reserve_exactly_one_job() {
    let fixture = Fixture::new();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let root = fixture.root.clone();
            let input = fixture.input.clone();
            std::thread::spawn(move || JobStore::import(&root, "race", &input).is_ok())
        })
        .collect();
    assert_eq!(
        handles
            .into_iter()
            .filter_map(|handle| handle.join().ok())
            .filter(|success| *success)
            .count(),
        1
    );
    assert_eq!(
        JobStore::open(&fixture.root, "race")
            .unwrap()
            .project()
            .unwrap()
            .revision,
        1
    );
}

#[test]
fn ir_checks_identity_locations_kinds_and_cross_platform_line_endings() {
    let source =
        SourceSnapshot::from_bytes(include_bytes!("../../../verification/greeting.py")).unwrap();
    let ir = ProjectIr::from_analysis(
        "demo",
        &source,
        include_bytes!("../../../schemas/analysis.json"),
    )
    .unwrap();
    assert_eq!(ir.symbols[0].id, 0);
    assert_eq!(ir.symbols[0].line, 1);
    assert_eq!(
        serde_json::from_slice::<ProjectIr>(&serde_json::to_vec(&ir).unwrap()).unwrap(),
        ir
    );
    let base: Value =
        serde_json::from_slice(include_bytes!("../../../schemas/analysis.json")).unwrap();
    for changes in [
        json!({"line":0}),
        json!({"line":999}),
        json!({"kind":"Unknown"}),
        json!({"name":""}),
    ] {
        let mut report = base.clone();
        for (key, value) in changes.as_object().unwrap() {
            report["symbols"][0][key] = value.clone();
        }
        assert!(
            ProjectIr::from_analysis("demo", &source, &serde_json::to_vec(&report).unwrap())
                .is_err()
        );
    }
    assert!(
        ProjectIr::from_analysis("other", &source, &serde_json::to_vec(&base).unwrap()).is_err()
    );
    for bytes in [
        b"a\nb\n".as_slice(),
        b"a\r\nb\r\n".as_slice(),
        b"a\rb\r".as_slice(),
    ] {
        assert_eq!(SourceSnapshot::from_bytes(bytes).unwrap().lines, 3);
    }
    assert!(SourceSnapshot::from_bytes(&[0xff]).is_err());
}

#[test]
fn replay_rejects_skipped_transitions_and_forged_adoption() {
    let fixture = Fixture::new();
    let mut events = fixture.store().events().unwrap();
    events.push(JobEvent {
        version: "1".into(),
        sequence: 2,
        timestamp_ms: 1,
        job_id: "demo".into(),
        event: EventData::Started {
            action: JobAction::Verify,
        },
    });
    assert!(Project::replay("demo", &events).is_err());
    events.truncate(1);
    events[0].event = EventData::Adopted {
        source: SourceSnapshot::from_bytes(b"").unwrap(),
        state: JobState::Verified,
        artifacts: vec![],
        ir: None,
    };
    assert!(Project::replay("demo", &events).is_err());
}

#[cfg(unix)]
#[test]
fn native_import_and_journals_reject_direct_symlinks() {
    let fixture = Fixture::new();
    let link = fixture._directory.path().join("linked.py");
    std::os::unix::fs::symlink(&fixture.input, &link).unwrap();
    assert!(JobStore::import(&fixture.root, "link", &link).is_err());
    fs::remove_file(fixture.journal().join("00000001.json")).unwrap();
    std::os::unix::fs::symlink(&fixture.input, fixture.journal().join("00000001.json")).unwrap();
    assert!(fixture.store().events().is_err());
}

#[test]
fn path_identity_is_checked_when_opening_a_job() {
    let fixture = Fixture::new();
    fs::write(
        fixture.project().join("job.json"),
        include_bytes!("../../../schemas/invalid.json"),
    )
    .unwrap();
    assert!(JobStore::open(&fixture.root, "demo").is_err());
    assert!(JobStore::open(&fixture.root, "../demo").is_err());
    assert!(JobStore::open(Path::new("missing-workspace"), "demo").is_err());
}

#[test]
fn shared_project_ir_and_event_examples_match_native_replay() {
    let events: Vec<JobEvent> =
        serde_json::from_slice(include_bytes!("../../../schemas/events.json")).unwrap();
    let project = Project::replay("demo", &events).unwrap();
    let expected: Value =
        serde_json::from_slice(include_bytes!("../../../schemas/project.json")).unwrap();
    assert_eq!(serde_json::to_value(&project).unwrap(), expected);
    let ir: ProjectIr = serde_json::from_slice(include_bytes!("../../../schemas/ir.json")).unwrap();
    ir.validate("demo", &project.source).unwrap();
    assert_eq!(project.ir.as_ref(), Some(&ir));
    let source = include_bytes!("../../../verification/greeting.py");
    assert_eq!(project.source, SourceSnapshot::from_bytes(source).unwrap());
    assert_eq!(
        project.artifacts[0].sha256,
        sha256(include_bytes!("../../../schemas/analysis.json"))
    );
}

#[test]
fn ir_preserves_all_inventory_kinds_and_rejects_invalid_source_snapshots() {
    let source = SourceSnapshot::from_bytes(b"\n\n\n\n\n").unwrap();
    let mut report: Value =
        serde_json::from_slice(include_bytes!("../../../schemas/analysis.json")).unwrap();
    report["sha256"] = json!(source.sha256);
    report["symbols"] = json!([
        {"kind":"FunctionDef","line":1,"name":"function"},
        {"kind":"AsyncFunctionDef","line":2,"name":"asynchronous"},
        {"kind":"ClassDef","line":3,"name":"Class"},
        {"kind":"Import","line":4,"name":"import package"},
        {"kind":"ImportFrom","line":5,"name":"from package import name"}
    ]);
    let bytes = serde_json::to_vec(&report).unwrap();
    let ir = ProjectIr::from_analysis("demo", &source, &bytes).unwrap();
    assert_eq!(ir.symbols.len(), 5);
    let mut invalid = source;
    invalid.path = "../outside.py".into();
    assert!(ProjectIr::from_analysis("demo", &invalid, &bytes).is_err());
}

#[test]
fn state_machine_covers_every_stage_action_pair() {
    use JobAction as A;
    use JobState as S;
    for state in [
        S::Imported,
        S::Analyzed,
        S::Drafted,
        S::Verified,
        S::Exported,
    ] {
        for action in [A::Analyze, A::Draft, A::Verify, A::Export] {
            let allowed = matches!(
                (state, action),
                (S::Imported, A::Analyze)
                    | (S::Analyzed, A::Draft)
                    | (S::Drafted | S::Verified, A::Verify | A::Export)
                    | (S::Exported, A::Verify)
            );
            assert_eq!(state.after(action).is_ok(), allowed, "{state:?} {action:?}");
        }
    }
}

#[test]
fn recovery_plan_reports_latest_failure_without_promoting_outputs() {
    use soulforge_core::store::{RecoveryRecommendation, UncommittedOutput};

    let fixture = Fixture::new();
    fixture.analyze(); // writes a controlled analysis fixture; no worker is launched
    let store = fixture.store();
    let before = store.recovery_plan().unwrap();
    assert_eq!(before.state, JobState::Analyzed);
    assert!(before.uncommitted_outputs.is_empty());

    let writer = store.writer().unwrap();
    writer.start(JobAction::Draft).unwrap();
    writer.fail(JobAction::Draft, "controlled failure").unwrap();
    drop(writer);
    let failed = store.recovery_plan().unwrap();
    assert_eq!(failed.state, JobState::Analyzed);
    assert_eq!(failed.recommendation, RecoveryRecommendation::ReviewFailure);
    assert_eq!(
        failed.recorded_failure.unwrap().message,
        "controlled failure"
    );

    fs::create_dir(fixture.output().join("draft")).unwrap();
    fs::write(fixture.output().join("verified.zip"), b"not verified").unwrap();
    let occupied = store.recovery_plan().unwrap();
    assert_eq!(occupied.state, JobState::Analyzed);
    assert_eq!(occupied.recommendation, RecoveryRecommendation::UseFreshJob);
    assert_eq!(
        occupied.uncommitted_outputs,
        [
            UncommittedOutput::DraftDirectory,
            UncommittedOutput::Archive
        ]
    );
    assert_eq!(occupied.recorded_failure.unwrap().action, JobAction::Draft);
    assert_eq!(store.events().unwrap().len() as u64, occupied.revision);
}
