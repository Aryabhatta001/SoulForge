mod outcome_review;
mod view;
mod worker_result;

use clap::{Args, Parser, Subcommand, ValueEnum};
use soulforge_core::contracts::{AppSpec, BehaviorContract, JobManifest, WorkerOutcome};
use soulforge_core::{
    project::JobAction,
    store::{JobStore, JobWriter},
};
use std::{
    io::Write,
    path::PathBuf,
    process::{Command, ExitCode},
};

use worker_result::{
    WorkerFailure, WorkerOutput, finish_worker, spawn_static_worker, spawn_worker,
};

#[derive(Parser)]
#[command(
    version,
    about = "Rewrites small Python programs in Rust and checks that both print the same"
)]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Args, Clone)]
struct Job {
    /// Unique local job ID
    id: String,
    #[arg(long, default_value = "workspace")]
    workspace: PathBuf,
}

#[derive(Args)]
struct Review {
    #[command(flatten)]
    job: Job,
    /// Confirm review of the contract and generated source
    #[arg(long, required = true)]
    approve: bool,
    /// Explicit native-only plan (verify) or handoff manifest (export) SHA-256
    #[arg(long)]
    native_sha256: Option<String>,
    /// Approved differential plan (verify) or export manifest SHA-256
    #[arg(long, conflicts_with = "native_sha256")]
    differential_sha256: Option<String>,
    /// Reported exact calibrated RAM benchmark for native export only
    #[arg(long, requires = "native_sha256")]
    benchmark: Option<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum ContractKind {
    Job,
    Behavior,
    WorkerOutcome,
    AppSpec,
}

#[derive(Subcommand)]
enum Action {
    /// Create a new workspace under an existing parent directory
    Init {
        #[arg(default_value = "workspace")]
        path: PathBuf,
    },
    /// Check a version 1 job manifest, behavior contract or draft worker outcome without Python
    Validate {
        manifest: PathBuf,
        #[arg(long, value_enum, default_value = "job")]
        kind: ContractKind,
        /// Print a versioned JSON validation report on stdout
        #[arg(long)]
        json: bool,
    },
    /// Copy a Python source file into a new job
    Import {
        #[command(flatten)]
        job: Job,
        source: PathBuf,
    },
    /// Track an existing Python-worker job without inferring verification
    Track(Job),
    /// Inspect persisted state and check source/artifact integrity without Python
    Status {
        #[command(flatten)]
        job: Job,
        #[arg(long)]
        json: bool,
    },
    /// Report unfinished work and uncommitted output without modifying the job
    RecoveryPlan(Job),
    /// Inspect a revision-bound cancellation request for a contained static action
    StaticCancelPlan(Job),
    /// Request cancellation; only the owning contained supervisor can act
    CancelStatic {
        #[command(flatten)]
        job: Job,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        request_sha256: String,
    },
    /// Inspect bounded static retry eligibility without starting a worker
    RetryStaticPlan {
        #[command(flatten)]
        job: Job,
        #[arg(long, value_enum)]
        action: StaticAction,
    },
    /// Copy only reviewed source into a fresh job; never resume or terminate old work
    RecoverFresh {
        #[command(flatten)]
        job: Job,
        new_id: String,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        source_sha256: String,
    },
    /// Check a fresh recovery lineage without executing or modifying either job
    FreshRecoveryStatus(Job),
    /// Copy exact approved manifest-listed Python source bytes into a separate bundle
    BundleImport {
        manifest: PathBuf,
        source_root: PathBuf,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        manifest_sha256: String,
    },
    /// Inspect a committed bundle and recheck source bytes
    BundleStatus {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Bind a logical graph to the exact imported bundle
    BundleGraph {
        id: String,
        graph: PathBuf,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Assemble only the exact approved multi-file greeting fixture
    BundleAssembleGreeting {
        id: String,
        graph: PathBuf,
        spec: PathBuf,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        manifest_sha256: String,
        #[arg(long)]
        graph_sha256: String,
        #[arg(long)]
        spec_sha256: String,
    },
    /// Inspect the exact unverified multi-file fixture candidate
    BundleCandidateStatus {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Plan a bounded native string-only multi-file candidate
    BundleStringPlan {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Assemble the exact reviewed string-only multi-file candidate
    BundleAssembleStrings {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        plan_sha256: String,
    },
    /// Reconcile the bounded string-only candidate source bytes
    BundleStringStatus {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Plan source-only package for exact committed fixture without writes
    BundlePackagePlan {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Materialize exact approved source-only package
    BundlePackage {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        manifest_sha256: String,
    },
    /// Recheck source-only package bytes and original committed fixture
    BundlePackageStatus {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Read-only approval plan for exact project-authored native bundle fixture
    FixturePlan {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Build and compare only the approved exact native fixture in pinned local Docker
    VerifyFixture {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        plan_sha256: String,
    },
    /// Inspect committed fixture-only result; never launches Docker
    FixtureStatus {
        id: String,
        #[arg(long, default_value = "workspace")]
        workspace: PathBuf,
    },
    /// Inspect a logical module graph and compare exact caller-supplied dependency locks
    GraphPlan {
        graph: PathBuf,
        /// Explicit separate read-only envelope with declared import edges
        #[arg(long)]
        include_edges: bool,
    },
    /// Compare bounded supplied typed observations without invoking either program
    CompareObservations { evidence: PathBuf },
    /// List documented native adapter capability limits
    AdapterRegistry,
    /// Inspect a proposed AppSpec against committed inventory without approval
    SpecPlan {
        #[command(flatten)]
        job: Job,
        spec: PathBuf,
    },
    /// Inspect a requested attempt budget without launching or authorizing retries
    AttemptPlan {
        #[command(flatten)]
        job: Job,
        #[arg(long, value_enum)]
        action: outcome_review::ExpectedAction,
        #[arg(long)]
        max_attempts: u16,
    },
    /// Inspect committed behavior evidence and hashes before human review
    ReviewPlan(Job),
    /// Summarize existing timing evidence linked to a committed verified job
    BenchmarkReport {
        #[command(flatten)]
        job: Job,
        evidence: PathBuf,
    },
    /// Summarize paired supplied resource evidence, without observing processes
    ResourceReport {
        #[command(flatten)]
        job: Job,
        evidence: PathBuf,
    },
    /// Compare signed differences within validated resource pairs
    ResourceCompare {
        #[command(flatten)]
        job: Job,
        evidence: PathBuf,
    },
    /// Record explicitly reviewed exact resource evidence immutably
    RecordResource {
        #[command(flatten)]
        job: Job,
        evidence: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        evidence_sha256: String,
    },
    /// Recheck stored resource evidence against the current job
    RecordedResource {
        #[command(flatten)]
        job: Job,
        digest: String,
    },
    /// Retain a typed scoped lesson proposal, never a promotion or executable strategy
    RecordLesson {
        #[command(flatten)]
        job: Job,
        proposal: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        proposal_sha256: String,
    },
    /// Inspect only this project's retained proposal metadata
    ListLessons(Job),
    /// Inspect a revision-bound retained lesson for local human review
    LessonReviewPlan {
        #[command(flatten)]
        job: Job,
        lesson_id: String,
    },
    /// Record a local human review acknowledgement, not strategy activation
    RecordLessonReview {
        #[command(flatten)]
        job: Job,
        lesson_id: String,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        review_sha256: String,
    },
    /// Append an explicitly reviewed proposal revocation without deletion
    RevokeLesson {
        #[command(flatten)]
        job: Job,
        lesson_id: String,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        proposal_sha256: String,
    },
    /// Record reviewed experiment metadata, never activate a strategy
    RecordExperiment {
        #[command(flatten)]
        job: Job,
        proposal: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        proposal_sha256: String,
    },
    /// Inspect this job's experiment proposals and rollback targets
    ListExperiments(Job),
    /// Withdraw a proposal without changing a strategy
    WithdrawExperiment {
        #[command(flatten)]
        job: Job,
        experiment_id: String,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        proposal_sha256: String,
    },
    /// Match a supplied worker report against independent expected identities and active job
    InspectWorkerOutcome {
        #[command(flatten)]
        job: Job,
        report: PathBuf,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        run_id: String,
        #[arg(long, value_enum)]
        action: outcome_review::ExpectedAction,
        #[arg(long)]
        request_id: Option<String>,
    },
    /// Print the committed job events as JSON without Python
    Events(Job),
    /// Print the persisted inventory IR as JSON without Python
    Ir(Job),
    /// Inspect locally supplied draft inventory v2; never updates v1 IR or authorizes execution
    InspectInventoryV2(Job),
    /// Create a static inventory without executing the input
    Analyze(Job),
    /// Retry a reviewed static no-child failure, bounded to three starts per job/action
    RetryStatic {
        #[command(flatten)]
        job: Job,
        #[arg(long, value_enum)]
        action: StaticAction,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        source_sha256: String,
    },
    /// Assemble only the exact shipped greeting from an explicitly bound approved AppSpec
    AssembleGreeting {
        #[command(flatten)]
        job: Job,
        spec: PathBuf,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        revision: u64,
        #[arg(long)]
        source_sha256: String,
        #[arg(long)]
        spec_sha256: String,
    },
    /// Inspect source-only packaging for the exact committed native greeting
    NativeSourcePackagePlan(Job),
    /// Materialize the approved exact native greeting source-only package
    NativeSourcePackage {
        #[command(flatten)]
        job: Job,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        manifest_sha256: String,
    },
    /// Recheck source-only package bytes against the committed native job
    NativeSourcePackageStatus(Job),
    /// Inspect the exact packaged native greeting fixture execution plan
    NativeFixturePlan(Job),
    /// Build and verify only the reviewed native greeting in pinned local Docker
    VerifyNativeFixture {
        #[command(flatten)]
        job: Job,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        plan_sha256: String,
    },
    /// Inspect native fixture evidence without launching anything
    NativeFixtureStatus(Job),
    /// Inspect a local native fixture evidence export manifest
    NativeEvidenceExportPlan(Job),
    /// Export only the approved exact native fixture source and receipts
    ExportNativeEvidence {
        #[command(flatten)]
        job: Job,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        manifest_sha256: String,
    },
    /// Reconcile exported evidence against the current verified fixture
    NativeEvidenceExportStatus(Job),
    /// Inspect an exact Linux greeting executable export plan
    NativeBinaryExportPlan(Job),
    /// Rebuild and retain only the exact previously verified Linux greeting
    ExportNativeBinary {
        #[command(flatten)]
        job: Job,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        plan_sha256: String,
    },
    /// Recheck local executable and retained receipts
    NativeBinaryExportStatus(Job),
    /// Inspect the exact two-attempt native greeting repair plan
    NativeRepairPlan(Job),
    /// Reproduce one fixed compile failure and one reviewed repair in pinned Docker
    VerifyNativeRepair {
        #[command(flatten)]
        job: Job,
        #[arg(long, required = true)]
        approve: bool,
        #[arg(long)]
        plan_sha256: String,
    },
    /// Reconcile bounded repair diagnostic and retained fixture evidence
    NativeRepairStatus(Job),
    /// Inspect the integrated native handoff manifest
    NativeHandoffPlan {
        #[command(flatten)]
        job: Job,
        #[arg(long)]
        benchmark: PathBuf,
    },
    /// Reconcile the integrated native handoff and its original receipts
    NativeHandoffStatus(Job),
    /// Review the pinned differential plan for a tracked zero-dependency CLI draft
    DifferentialPlan(Job),
    /// Reconcile a completed native differential run
    DifferentialStatus(Job),
    /// Inspect the exact differential export manifest
    DifferentialExportPlan(Job),
    /// Recheck a completed differential export against the original evidence
    DifferentialExportStatus(Job),
    /// Translate supported string programs into a Rust source draft
    Draft(Job),
    /// Show the Python source, the Rust draft and the expected output for reading
    Review(Job),
    /// Compare Python and Rust output in disposable Linux containers
    Verify(Review),
    /// Reverify and package the reviewed Rust project and reports
    Export(Review),
}

impl Action {
    /// The worker step and job a failure message should talk about.
    fn step(&self) -> (Option<JobAction>, Option<Job>) {
        let (step, job) = match self {
            Self::Analyze(job) => (Some(JobAction::Analyze), job),
            Self::Draft(job) => (Some(JobAction::Draft), job),
            Self::Verify(review) => (Some(JobAction::Verify), &review.job),
            Self::Export(review) => (Some(JobAction::Export), &review.job),
            Self::Review(job) | Self::Status { job, .. } => (None, job),
            _ => return (None, None),
        };
        (step, Some(job.clone()))
    }
}

#[derive(Clone, Copy, ValueEnum)]
enum StaticAction {
    Analyze,
    Draft,
}

impl From<StaticAction> for JobAction {
    fn from(action: StaticAction) -> Self {
        match action {
            StaticAction::Analyze => Self::Analyze,
            StaticAction::Draft => Self::Draft,
        }
    }
}

fn worker(action: JobAction, job: Job, approve: bool) -> Result<ExitCode, String> {
    #[cfg(windows)]
    if matches!(action, JobAction::Analyze | JobAction::Draft) && containment_requested() {
        contained_python_path()?;
    }
    let store =
        JobStore::open_or_adopt(&job.workspace, &job.id).map_err(|error| error.to_string())?;
    let writer = store.writer().map_err(|error| error.to_string())?;
    writer
        .start_worker_action(action)
        .map_err(|error| error.to_string())?;
    if view::is_person() {
        view::started(action);
    }
    execute_started_worker(action, &job, approve, &writer)
}

fn execute_started_worker(
    action: JobAction,
    job: &Job,
    approve: bool,
    writer: &JobWriter,
) -> Result<ExitCode, String> {
    let output = finish_worker(
        action,
        worker_output(action, job, approve, writer),
        |stdout| writer.complete(action, stdout),
        |message| writer.fail(action, message),
    )?;
    if view::is_person() {
        let project = JobStore::open(&job.workspace, &job.id)
            .and_then(|store| store.project())
            .map_err(|error| error.to_string())?;
        view::finished(action, job, &project);
        return Ok(ExitCode::SUCCESS);
    }
    std::io::stdout()
        .write_all(&output)
        .map_err(|error| error.to_string())?;
    Ok(ExitCode::SUCCESS)
}

fn python_worker_command() -> Command {
    #[cfg(windows)]
    let mut cmd = Command::new("py");
    #[cfg(windows)]
    cmd.arg("-3.13");
    #[cfg(not(windows))]
    let mut cmd = Command::new("python3");
    cmd.args(["-I", "-X", "utf8"]);
    cmd
}

fn worker_output(
    action: JobAction,
    job: &Job,
    approve: bool,
    _writer: &JobWriter,
) -> Result<WorkerOutput, WorkerFailure> {
    #[cfg(windows)]
    if matches!(action, JobAction::Analyze | JobAction::Draft) && containment_requested() {
        let exe = std::env::current_exe()
            .map_err(|error| WorkerFailure::ExecutableLocation(error.kind()))?;
        let project = JobStore::open(&job.workspace, &job.id)
            .and_then(|store| store.project())
            .map_err(|error| WorkerFailure::Wait(error.kind()))?;
        if project.active_action != Some(action) {
            return Err(WorkerFailure::Wait(std::io::ErrorKind::InvalidData));
        }
        // The helper is this exact CLI, not an arbitrary supplied program.
        let mut helper = Command::new(exe);
        helper
            .arg("--soulforge-static-gate-internal")
            .arg(&job.id)
            .arg(&job.workspace)
            .arg(project.revision.to_string())
            .arg(&project.source.sha256)
            .arg(if action == JobAction::Analyze {
                "analyze"
            } else {
                "draft"
            });
        let ticket = _writer
            .prepare_static_cancel()
            .map_err(|error| WorkerFailure::Wait(error.kind()))?;
        let result = worker_result::spawn_contained_static_worker(&mut helper, || {
            ticket.acknowledge_request()
        });
        if let Err(WorkerFailure::StaticCancelled {
            direct_child_reaped,
            owned_job_empty_before_close,
        }) = &result
        {
            ticket
                .record_stop_observation(*direct_child_reaped, *owned_job_empty_before_close)
                .map_err(|error| WorkerFailure::Wait(error.kind()))?;
        }
        return result;
    }
    let mut cmd = build_worker_command(action, job, approve)?;
    match action {
        JobAction::Analyze | JobAction::Draft => spawn_static_worker(&mut cmd),
        JobAction::Verify | JobAction::Export => spawn_worker(&mut cmd),
    }
}

fn worker_script() -> Result<PathBuf, WorkerFailure> {
    let exe =
        std::env::current_exe().map_err(|error| WorkerFailure::ExecutableLocation(error.kind()))?;
    let bundled = exe.with_file_name("intelligence").join("worker.py");
    let script = if bundled.is_file() {
        bundled
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../intelligence/worker.py")
    };
    if !script.is_file() {
        return Err(WorkerFailure::MissingWorker);
    }
    Ok(script)
}

fn build_worker_command(
    action: JobAction,
    job: &Job,
    approve: bool,
) -> Result<Command, WorkerFailure> {
    let script = worker_script()?;
    let mut cmd = python_worker_command();
    cmd.arg(script);
    cmd.arg(match action {
        JobAction::Analyze => "analyze",
        JobAction::Draft => "draft",
        JobAction::Verify => "verify",
        JobAction::Export => "export",
    })
    .arg(&job.id)
    .arg("--workspace")
    .arg(&job.workspace);
    if approve {
        cmd.arg("--approve");
    }
    Ok(cmd)
}

#[cfg(windows)]
fn containment_requested() -> bool {
    std::env::var_os("SOULFORGE_WINDOWS_CONTAINED_STATIC").as_deref()
        == Some(std::ffi::OsStr::new("1"))
}

#[cfg(windows)]
fn contained_python_path() -> Result<PathBuf, String> {
    use std::os::windows::fs::MetadataExt;
    use std::path::{Component, Prefix};
    let path = std::env::var_os("SOULFORGE_WINDOWS_CONTAINED_PYTHON")
        .map(PathBuf::from)
        .ok_or_else(|| {
            "contained Windows static mode requires an explicit native Python 3.13 executable"
                .to_owned()
        })?;
    if !path.is_absolute()
        || !matches!(path.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
        || path
            .file_name()
            .and_then(|name| name.to_str())
            .is_none_or(|name| !name.eq_ignore_ascii_case("python.exe"))
    {
        return Err("contained static mode requires an absolute local python.exe path".into());
    }
    // WindowsApps aliases can broker Python outside the Job Object. Refuse
    // reparse files/ancestors rather than resolving them and silently escaping.
    for (index, ancestor) in path.ancestors().enumerate() {
        let m = std::fs::symlink_metadata(ancestor)
            .map_err(|_| "contained Python path is unavailable".to_owned())?;
        if m.file_attributes() & 0x400 != 0
            || (index == 0 && !m.is_file())
            || (index != 0 && !m.is_dir())
        {
            return Err(
                "contained Python must be a native regular executable with non-reparse ancestors"
                    .into(),
            );
        }
    }
    Ok(path)
}

#[cfg(windows)]
fn contained_worker_command(action: JobAction, job: &Job) -> Result<Command, String> {
    let python = contained_python_path()?;
    let script = worker_script().map_err(|error| error.to_string())?;
    let mut cmd = Command::new(python);
    // Check version and run the trusted worker in the SAME native Python
    // process. No py launcher or separate version-check process is involved.
    cmd.args(["-I", "-X", "utf8", "-c",
        "import sys, runpy; sys.version_info[:2] == (3, 13) or sys.exit(103); sys.argv = sys.argv[1:]; runpy.run_path(sys.argv[0], run_name='__main__')"])
        .arg(script)
        .arg(if action == JobAction::Analyze { "analyze" } else { "draft" })
        .arg(&job.id).arg("--workspace").arg(&job.workspace);
    Ok(cmd)
}

/// This internal helper starts only the fixed trusted static worker using the
/// explicitly configured, preflighted native Python interpreter.
/// EOF, partial or extra bytes deny launch. The gate is a local cooperation
/// mechanism, not an authentication/security boundary against hostile users.
#[cfg(windows)]
fn static_worker_gate(
    job: &Job,
    action: StaticAction,
    revision: u64,
    source_sha256: &str,
) -> Result<ExitCode, String> {
    use std::io::Read;
    use std::process::Stdio;
    let mut gate = Vec::new();
    std::io::stdin()
        .lock()
        .take((worker_result::STATIC_GATE.len() + 1) as u64)
        .read_to_end(&mut gate)
        .map_err(|_| "static launch gate unavailable".to_owned())?;
    if gate != worker_result::STATIC_GATE {
        return Err("static launch gate denied".into());
    }
    let action = JobAction::from(action);
    // Require the genuine committed active static action before starting any worker.
    let store = JobStore::open(&job.workspace, &job.id)
        .map_err(|_| "static launch identity unavailable".to_owned())?;
    let project = store
        .project()
        .map_err(|_| "static launch identity invalid".to_owned())?;
    let observed = store
        .recovery_plan()
        .map_err(|_| "static launch lock observation failed".to_owned())?;
    if project.active_action != Some(action)
        || project.revision != revision
        || project.source.sha256 != source_sha256
        || observed.revision != revision
        || observed.unfinished_action != Some(action)
        || !observed.lock_observed
        || store
            .project()
            .map_err(|_| "static launch identity invalid".to_owned())?
            != project
    {
        return Err("static launch identity, action or lock mismatch".into());
    }
    let status = contained_worker_command(action, job)?
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|_| "static helper could not start worker".to_owned())?;
    // Preserve the worker's platform exit code rather than truncating to u8.
    std::process::exit(status.code().unwrap_or(1));
}

#[cfg(windows)]
fn internal_gate_args(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<ExitCode, String> {
    fn text(arg: Option<std::ffi::OsString>) -> Result<String, String> {
        arg.and_then(|arg| arg.into_string().ok())
            .ok_or_else(|| "invalid static helper identity".to_owned())
    }
    let id = text(args.next())?;
    let workspace = PathBuf::from(
        args.next()
            .ok_or_else(|| "invalid static helper workspace".to_owned())?,
    );
    let revision = text(args.next())?
        .parse::<u64>()
        .map_err(|_| "invalid static helper revision".to_owned())?;
    let source_sha256 = text(args.next())?;
    let action = match text(args.next())?.as_str() {
        "analyze" => StaticAction::Analyze,
        "draft" => StaticAction::Draft,
        _ => return Err("invalid static helper action".into()),
    };
    if args.next().is_some() {
        return Err("unexpected static helper argument".into());
    }
    static_worker_gate(&Job { id, workspace }, action, revision, &source_sha256)
}

fn main() -> ExitCode {
    #[cfg(windows)]
    {
        let mut args = std::env::args_os().skip(1);
        if args.next().as_deref() == Some(std::ffi::OsStr::new("--soulforge-static-gate-internal"))
        {
            return match internal_gate_args(args) {
                Ok(code) => code,
                Err(error) => {
                    eprintln!("{error}");
                    ExitCode::FAILURE
                }
            };
        }
    }
    // On Windows the default executable main-thread stack is too small for
    // the growing debug Clap command tree. Keep the internal inert gate on
    // the original thread; parse/dispatch public CLI on one bounded stack.
    #[cfg(windows)]
    {
        match std::thread::Builder::new()
            .name("soulforge-cli".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(run_cli)
        {
            Ok(thread) => match thread.join() {
                Ok(code) => code,
                Err(_) => {
                    eprintln!("SoulForge command failed unexpectedly");
                    ExitCode::FAILURE
                }
            },
            Err(error) => {
                eprintln!("Cannot start SoulForge command ({:?})", error.kind());
                ExitCode::FAILURE
            }
        }
    }
    #[cfg(not(windows))]
    run_cli()
}

#[inline(never)]
fn run_cli() -> ExitCode {
    let command = match Cli::try_parse() {
        Ok(cli) => cli.command,
        Err(error) => return usage(&error),
    };
    let (step, step_job) = command.step();
    let result = match command {
        Action::Init { path } => soulforge_core::init_workspace(&path)
            .map(|()| {
                if view::is_person() {
                    view::created(&path);
                } else {
                    println!("Created workspace at {}", path.display());
                }
                ExitCode::SUCCESS
            })
            .map_err(|error| format!("Cannot create workspace at {}: {error}", path.display())),
        Action::Validate {
            manifest,
            kind,
            json,
        } => validate(&manifest, kind, json),
        Action::Import { job, source } => JobStore::import(&job.workspace, &job.id, &source)
            .map(|store| {
                if view::is_person() {
                    view::imported(&job, &source);
                } else {
                    println!("{}", store.manifest_path().display());
                }
                ExitCode::SUCCESS
            })
            .map_err(|error| error.to_string()),
        Action::Track(job) => JobStore::adopt(&job.workspace, &job.id)
            .and_then(|store| store.project())
            .map(|project| {
                println!("Tracking job {} / {:?}", project.id, project.state);
                ExitCode::SUCCESS
            })
            .map_err(|error| error.to_string()),
        Action::Status { job, json: true } => status_json(&job),
        Action::Status { job, json: false } => inspect(&job, |store| {
            let project = store.project().map_err(|error| error.to_string())?;
            if view::is_person() {
                view::status(&job, &project);
            } else {
                println!(
                    "Job {} / {:?}\nSource SHA-256 {}\nRevision {}",
                    project.id, project.state, project.source.sha256, project.revision
                );
                if let Some(action) = project.active_action {
                    println!("Unfinished action: {action:?}");
                }
                if let Some(error) = project.last_error {
                    println!("Last error: {error}");
                }
            }
            Ok(())
        }),
        Action::RecoveryPlan(job) => inspect(&job, |store| {
            let plan = store.recovery_plan().map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&plan).map_err(|error| error.to_string())?
            );
            Ok(())
        }),
        Action::StaticCancelPlan(job) => inspect(&job, |store| {
            let plan = store.static_cancel_plan().map_err(|error| error.to_string())?;
            println!("{}", serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::CancelStatic { job, approve, request_sha256 } => inspect(&job, |store| {
            let receipt = store.request_static_cancel(approve, &request_sha256)
                .map_err(|error| error.to_string())?;
            println!("{}", serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::RetryStaticPlan { job, action } => inspect(&job, |store| {
            let plan = store.static_retry_plan(action.into()).map_err(|error| error.to_string())?;
            println!("{}", serde_json::to_string_pretty(&plan).map_err(|error| error.to_string())?);
            Ok(())
        }),
        Action::RecoverFresh { job, new_id, approve, revision, source_sha256 } =>
            JobStore::recover_fresh(&job.workspace, &job.id, &new_id, approve, revision, &source_sha256)
                .map_err(|e| e.to_string())
                .and_then(|receipt| serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string()))
                .map(|json| { println!("{json}"); ExitCode::SUCCESS }),
        Action::FreshRecoveryStatus(job) =>
            JobStore::fresh_recovery_status(&job.workspace, &job.id)
                .map_err(|error| error.to_string())
                .and_then(|status| serde_json::to_string_pretty(&status).map_err(|error| error.to_string()))
                .map(|json| { println!("{json}"); ExitCode::SUCCESS }),
        Action::BundleImport {manifest,source_root,workspace,approve,manifest_sha256} =>
            soulforge_core::store::import_bundle(&workspace,&source_root,&manifest,approve,&manifest_sha256)
                .map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string()))
                .map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundleStatus {id,workspace} =>
            soulforge_core::store::bundle_status(&workspace,&id)
                .map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string()))
                .map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundleGraph {id,graph,workspace} =>
            soulforge_core::store::bundle_graph(&workspace,&id,&graph)
                .map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string()))
                .map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundleAssembleGreeting {id,graph,spec,workspace,approve,manifest_sha256,graph_sha256,spec_sha256} =>
            soulforge_core::store::assemble_bundle_greeting(&workspace,&id,&graph,&spec,soulforge_core::store::BundleApproval{approved:approve,manifest_digest:&manifest_sha256,graph_digest:&graph_sha256,spec_digest:&spec_sha256})
                .map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string()))
                .map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundleCandidateStatus {id,workspace} =>
            soulforge_core::store::bundle_candidate_status(&workspace,&id)
                .map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string()))
                .map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundleStringPlan {id,workspace} => soulforge_core::store::bundle_string_plan(&workspace,&id).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundleAssembleStrings {id,workspace,approve,plan_sha256} => soulforge_core::store::assemble_bundle_strings(&workspace,&id,approve,&plan_sha256).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundleStringStatus {id,workspace} => soulforge_core::store::bundle_string_status(&workspace,&id).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundlePackagePlan {id,workspace} => soulforge_core::store::bundle_package_plan(&workspace,&id).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundlePackage {id,workspace,approve,manifest_sha256} => soulforge_core::store::bundle_package(&workspace,&id,approve,&manifest_sha256).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::BundlePackageStatus {id,workspace} => soulforge_core::store::bundle_package_status(&workspace,&id).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::FixturePlan {id,workspace} => soulforge_core::store::fixture_plan(&workspace,&id).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::VerifyFixture {id,workspace,approve,plan_sha256} => soulforge_core::store::verify_fixture(&workspace,&id,approve,&plan_sha256).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::FixtureStatus {id,workspace} => soulforge_core::store::fixture_status(&workspace,&id).map_err(|e|e.to_string()).and_then(|r|serde_json::to_string_pretty(&r).map_err(|e|e.to_string())).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::GraphPlan {graph, include_edges: true} => soulforge_core::contracts::graph_edges_inspection(&graph)
            .map_err(|e| e.to_string())
            .and_then(|report| serde_json::to_string_pretty(&report).map_err(|e| e.to_string()))
            .map(|json| {println!("{json}"); ExitCode::SUCCESS}),
        Action::GraphPlan {graph, include_edges: false} => soulforge_core::contracts::graph_plan(&graph)
            .map_err(|e| e.to_string())
            .and_then(|plan| serde_json::to_string_pretty(&plan).map_err(|e| e.to_string()))
            .map(|json| {println!("{json}"); ExitCode::SUCCESS}),
        Action::CompareObservations {evidence} => soulforge_core::contracts::compare_observations(&evidence).map_err(|e|e.to_string()).and_then(|r|{
            let code=if r.matches{ExitCode::SUCCESS}else{ExitCode::FAILURE};
            println!("{}",serde_json::to_string_pretty(&r).map_err(|e|e.to_string())?);
            Ok(code)
        }),
        Action::AdapterRegistry => serde_json::to_string_pretty(&serde_json::json!({"version":"1","authority":"none","adapters":soulforge_core::contracts::adapter_registry()}))
            .map_err(|e|e.to_string()).map(|json|{println!("{json}");ExitCode::SUCCESS}),
        Action::SpecPlan { job, spec } => inspect(&job, |store| {
            let plan = store.spec_plan(&spec).map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::AttemptPlan {
            job,
            action,
            max_attempts,
        } => inspect(&job, |store| {
            let plan = store
                .attempt_plan(action.into(), max_attempts)
                .map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&plan).map_err(|error| error.to_string())?
            );
            Ok(())
        }),
        Action::ReviewPlan(job) => inspect(&job, |store| {
            let plan = store.review_plan().map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&plan).map_err(|error| error.to_string())?
            );
            Ok(())
        }),
        Action::BenchmarkReport { job, evidence } => inspect(&job, |store| {
            let report = store
                .benchmark_report(&evidence)
                .map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?
            );
            Ok(())
        }),
        Action::ResourceReport { job, evidence } => inspect(&job, |store| {
            let report = store
                .resource_report(&evidence)
                .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::ResourceCompare { job, evidence } => inspect(&job, |store| {
            let result = store.resource_pair_comparison(&evidence).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::RecordResource {
            job,
            evidence,
            approve,
            revision,
            evidence_sha256,
        } => inspect(&job, |store| {
            let report = store
                .record_resource(&evidence, approve, revision, &evidence_sha256)
                .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::RecordedResource { job, digest } => inspect(&job, |store| {
            let report = store
                .recorded_resource(&digest)
                .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::RecordLesson {
            job,
            proposal,
            approve,
            revision,
            proposal_sha256,
        } => inspect(&job, |store| {
            let report = store
                .record_lesson(&proposal, approve, revision, &proposal_sha256)
                .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::ListLessons(job) => inspect(&job, |store| {
            let report = store.list_lessons().map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::LessonReviewPlan { job, lesson_id } => inspect(&job, |store| {
            let plan = store.lesson_review_plan(&lesson_id).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::RecordLessonReview { job, lesson_id, approve, review_sha256 } => inspect(&job, |store| {
            let plan = store.record_lesson_review(&lesson_id, approve, &review_sha256).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&plan).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::RevokeLesson {
            job,
            lesson_id,
            approve,
            proposal_sha256,
        } => inspect(&job, |store| {
            let report = store
                .revoke_lesson(&lesson_id, approve, &proposal_sha256)
                .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::RecordExperiment {job,proposal,approve,revision,proposal_sha256} => inspect(&job, |store| {
            let report=store.record_experiment(&proposal,approve,revision,&proposal_sha256).map_err(|e|e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?); Ok(())
        }),
        Action::ListExperiments(job) => inspect(&job, |store| {
            let report=store.list_experiments().map_err(|e|e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?); Ok(())
        }),
        Action::WithdrawExperiment {job,experiment_id,approve,proposal_sha256} => inspect(&job, |store| {
            let report=store.withdraw_experiment(&experiment_id,approve,&proposal_sha256).map_err(|e|e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&report).map_err(|e|e.to_string())?); Ok(())
        }),
        Action::InspectWorkerOutcome {
            job,
            report,
            revision,
            run_id,
            action,
            request_id,
        } => inspect(&job, |store| {
            let report = outcome_review::inspect(
                &store,
                &job.id,
                &report,
                revision,
                &run_id,
                action.into(),
                request_id.as_deref(),
            )?;
            println!(
                "{}",
                serde_json::to_string_pretty(&report).map_err(|error| error.to_string())?
            );
            Ok(())
        }),
        Action::Events(job) => inspect(&job, |store| {
            let events = store.events().map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&events).map_err(|error| error.to_string())?
            );
            Ok(())
        }),
        Action::InspectInventoryV2(job) => inspect(&job, |store| {
            let view = store.inspect_inventory_v2().map_err(|error| error.to_string())?;
            println!("{}", serde_json::to_string_pretty(&view).map_err(|error| error.to_string())?);
            Ok(())
        }),
        Action::Ir(job) => inspect(&job, |store| {
            let project = store.project().map_err(|error| error.to_string())?;
            let ir = project.ir.ok_or("job has no IR; run analyze first")?;
            println!(
                "{}",
                serde_json::to_string_pretty(&ir).map_err(|error| error.to_string())?
            );
            Ok(())
        }),
        Action::Analyze(job) => worker(JobAction::Analyze, job, false),
        Action::RetryStatic {job, action, approve, revision, source_sha256} => {
            (|| {
                let action = action.into();
                #[cfg(windows)]
                if containment_requested() { contained_python_path()?; }
                let store = JobStore::open(&job.workspace, &job.id).map_err(|e| e.to_string())?;
                let writer = store.writer().map_err(|e| e.to_string())?;
                writer.start_reviewed_static_retry(action, approve, revision, &source_sha256)
                    .map_err(|e| e.to_string())?;
                execute_started_worker(action, &job, false, &writer)
            })()
        },
        Action::AssembleGreeting {
            job,
            spec,
            approve,
            revision,
            source_sha256,
            spec_sha256,
        } => inspect(&job, |store| {
            let result = store
                .assemble_greeting(&spec, approve, revision, &source_sha256, &spec_sha256)
                .map_err(|e| e.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?
            );
            Ok(())
        }),
        Action::NativeSourcePackagePlan(job) => inspect(&job, |store| {
            let result = store.native_source_package_plan().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeSourcePackage { job, approve, manifest_sha256 } => inspect(&job, |store| {
            let result = store.native_source_package(approve, &manifest_sha256).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeSourcePackageStatus(job) => inspect(&job, |store| {
            let result = store.native_source_package_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeFixturePlan(job) => inspect(&job, |store| {
            let result = store.native_fixture_plan().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::VerifyNativeFixture { job, approve, plan_sha256 } => inspect(&job, |store| {
            let result = store.verify_native_fixture(approve, &plan_sha256).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeFixtureStatus(job) => inspect(&job, |store| {
            let result = store.native_fixture_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeEvidenceExportPlan(job) => inspect(&job, |store| {
            let result = store.native_evidence_export_plan().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::ExportNativeEvidence { job, approve, manifest_sha256 } => inspect(&job, |store| {
            let result = store.export_native_evidence(approve, &manifest_sha256).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeEvidenceExportStatus(job) => inspect(&job, |store| {
            let result = store.native_evidence_export_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeBinaryExportPlan(job) => inspect(&job, |store| {
            let result = store.native_binary_export_plan().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::ExportNativeBinary { job, approve, plan_sha256 } => inspect(&job, |store| {
            let result = store.export_native_binary(approve, &plan_sha256).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeBinaryExportStatus(job) => inspect(&job, |store| {
            let result = store.native_binary_export_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeRepairPlan(job) => inspect(&job, |store| {
            let result = store.native_repair_plan().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::VerifyNativeRepair { job, approve, plan_sha256 } => inspect(&job, |store| {
            let result = store.verify_native_repair(approve, &plan_sha256).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeRepairStatus(job) => inspect(&job, |store| {
            let result = store.native_repair_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::Draft(job) => worker(JobAction::Draft, job, false),
        Action::Review(job) => inspect(&job, |store| view::review(&job, &store)),
        Action::NativeHandoffPlan {job, benchmark} => inspect(&job, |store| {
            let result = store.native_handoff_plan(&benchmark).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::NativeHandoffStatus(job) => inspect(&job, |store| {
            let result = store.native_handoff_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::DifferentialPlan(job) => inspect(&job, |store| {
            let result = store.differential_plan().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::DifferentialStatus(job) => inspect(&job, |store| {
            let result = store.differential_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::DifferentialExportPlan(job) => inspect(&job, |store| {
            let result = store.differential_export_plan().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::DifferentialExportStatus(job) => inspect(&job, |store| {
            let result = store.differential_export_status().map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::Verify(review) if review.differential_sha256.is_some() => inspect(&review.job, |store| {
            let digest = review.differential_sha256.as_deref().ok_or("missing differential digest")?;
            let result = store.verify_differential(review.approve,digest).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::Export(review) if review.differential_sha256.is_some() => inspect(&review.job, |store| {
            let digest = review.differential_sha256.as_deref().ok_or("missing differential digest")?;
            let result = store.export_differential(review.approve,digest).map_err(|e| e.to_string())?;
            println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
            Ok(())
        }),
        Action::Verify(review) => match review.native_sha256 {
            Some(digest) => inspect(&review.job, |store| {
                if review.benchmark.is_some() {
                    return Err("--benchmark is only for native export".into());
                }
                let result = store.verify_native_fixture(review.approve, &digest).map_err(|e| e.to_string())?;
                println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
                Ok(())
            }),
            None => worker(JobAction::Verify, review.job, review.approve),
        },
        Action::Export(review) => match review.native_sha256 {
            Some(digest) => inspect(&review.job, |store| {
                                let benchmark = review.benchmark.as_ref().ok_or("--benchmark is required for native export")?;
                let result = store.export_native_handoff(review.approve, &digest, benchmark).map_err(|e| e.to_string())?;
                println!("{}", serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?);
                Ok(())
            }),
            None => worker(JobAction::Export, review.job, review.approve),
        },
    };
    result.unwrap_or_else(|message| {
        if view::is_person() {
            view::failed(&message, step, step_job.as_ref());
        } else {
            eprintln!("{message}");
        }
        ExitCode::FAILURE
    })
}

/// Same text and exit codes as `Cli::parse`, plus a short guide for people.
fn usage(error: &clap::Error) -> ExitCode {
    use clap::error::ErrorKind;
    let mut arguments = std::env::args_os().skip(1);
    let first = arguments.next();
    let short = first.is_none() || (first.is_some_and(|a| a == "-h") && arguments.next().is_none());
    if view::is_person() && short {
        view::welcome();
    } else {
        let _ = error.print();
        if view::is_person()
            && error.kind() == ErrorKind::MissingRequiredArgument
            && std::env::args_os()
                .nth(1)
                .is_some_and(|a| a == "verify" || a == "export")
        {
            view::needs_approval();
        }
    }
    ExitCode::from(u8::try_from(error.exit_code()).unwrap_or(2))
}

/// Success preserves the original Project JSON. Failure is a separate, redacted
/// envelope, never a partial Project, and still exits nonzero.
fn status_json(job: &Job) -> Result<ExitCode, String> {
    use soulforge_core::store::IntegrityViolation;
    use std::io::ErrorKind;
    let result = JobStore::open(&job.workspace, &job.id).and_then(|store| store.project());
    match result {
        Ok(project) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&project).map_err(|e| e.to_string())?
            );
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => {
            let (code, message) = match error
                .get_ref()
                .and_then(|e| e.downcast_ref::<IntegrityViolation>())
            {
                Some(IntegrityViolation::SourceChanged) => (
                    "source_changed",
                    "Imported source changed; use a fresh job ID.",
                ),
                Some(IntegrityViolation::ArtifactChanged(_)) => (
                    "artifact_changed",
                    "A committed artifact changed; inspect the job before continuing.",
                ),
                None => match error.kind() {
                    ErrorKind::NotFound => (
                        "required_input_missing",
                        "A required workspace or job input is missing.",
                    ),
                    ErrorKind::PermissionDenied => (
                        "permission_denied",
                        "A required workspace or job input cannot be read.",
                    ),
                    ErrorKind::InvalidData | ErrorKind::InvalidInput => (
                        "invalid_job_data",
                        "Job metadata or integrity validation failed.",
                    ),
                    _ => ("inspection_failed", "Job status could not be inspected."),
                },
            };
            println!(
                "{}",
                serde_json::json!({
                    "version": "1", "kind": "status_diagnostic", "valid": false,
                    "diagnostics": [{"code": code, "message": message}]
                })
            );
            // Preserve stderr and failure exit code for existing callers.
            Err(error.to_string())
        }
    }
}

fn inspect(
    job: &Job,
    action: impl FnOnce(JobStore) -> Result<(), String>,
) -> Result<ExitCode, String> {
    let store = JobStore::open(&job.workspace, &job.id).map_err(|error| error.to_string())?;
    action(store)?;
    Ok(ExitCode::SUCCESS)
}

fn validate(path: &std::path::Path, kind: ContractKind, json: bool) -> Result<ExitCode, String> {
    let (kind, result) = match kind {
        ContractKind::Job => (
            "job",
            JobManifest::read(path).map(|job| format!("Valid job {}", job.id())),
        ),
        ContractKind::Behavior => (
            "behavior",
            BehaviorContract::read(path).map(|contract| {
                format!(
                    "Valid behavior contract / {} evidence entries",
                    contract.evidence().len()
                )
            }),
        ),
        ContractKind::AppSpec => (
            "app-spec",
            AppSpec::read(path).map(|_| "Valid proposed AppSpec".into()),
        ),
        ContractKind::WorkerOutcome => (
            "worker-outcome",
            WorkerOutcome::read(path).map(|_| "Valid draft worker outcome".into()),
        ),
    };
    if json {
        let valid = result.is_ok();
        let diagnostics: Vec<_> = result
            .err()
            .map(|error| error.diagnostic())
            .into_iter()
            .collect();
        println!(
            "{}",
            serde_json::json!({
                "version": "1",
                "kind": kind,
                "valid": valid,
                "diagnostics": diagnostics,
            })
        );
        return Ok(if valid {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    println!("{}", result.map_err(|error| error.to_string())?);
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod launcher_tests {
    #[test]
    fn worker_launcher_preserves_isolated_utf8_and_windows_313_selection() {
        let cmd = super::python_worker_command();
        let args = cmd.get_args().collect::<Vec<_>>();
        #[cfg(windows)]
        {
            assert_eq!(cmd.get_program(), "py");
            assert_eq!(args, ["-3.13", "-I", "-X", "utf8"]);
        }
        #[cfg(not(windows))]
        {
            assert_eq!(cmd.get_program(), "python3");
            assert_eq!(args, ["-I", "-X", "utf8"]);
        }
    }
}
