use clap::{Args, Parser, Subcommand, ValueEnum};
use soulforge_core::contracts::{BehaviorContract, JobManifest};
use soulforge_core::{project::JobAction, store::JobStore};
use std::{
    io::Write,
    path::PathBuf,
    process::{Command, ExitCode},
};

#[derive(Parser)]
#[command(version, about = "Manage local SoulForge reconstruction jobs")]
struct Cli {
    #[command(subcommand)]
    command: Action,
}

#[derive(Args)]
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
}

#[derive(Clone, Copy, ValueEnum)]
enum ContractKind {
    Job,
    Behavior,
}

#[derive(Subcommand)]
enum Action {
    /// Create a new workspace under an existing parent directory
    Init {
        #[arg(default_value = "workspace")]
        path: PathBuf,
    },
    /// Check a version 1 job manifest or behavior contract without Python
    Validate {
        manifest: PathBuf,
        #[arg(long, value_enum, default_value = "job")]
        kind: ContractKind,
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
    /// Print the committed job events as JSON without Python
    Events(Job),
    /// Print the persisted inventory IR as JSON without Python
    Ir(Job),
    /// Create a static inventory without executing the input
    Analyze(Job),
    /// Translate supported string programs into a Rust source draft
    Draft(Job),
    /// Compare Python and Rust output in disposable Linux containers
    Verify(Review),
    /// Reverify and package the reviewed Rust project and reports
    Export(Review),
}

fn worker(action: JobAction, job: Job, approve: bool) -> Result<ExitCode, String> {
    let store =
        JobStore::open_or_adopt(&job.workspace, &job.id).map_err(|error| error.to_string())?;
    let writer = store.writer().map_err(|error| error.to_string())?;
    writer.start(action).map_err(|error| error.to_string())?;
    let result = worker_output(action, &job, approve);
    match result {
        Ok(output) if output.status.success() => {
            if let Err(error) = writer.complete(action, &output.stdout) {
                let detail = format!("worker output was not accepted: {error}");
                writer.fail(action, &detail).map_err(|record_error| {
                    format!("{detail}; cannot record failure: {record_error}")
                })?;
                return Err(detail);
            }
            std::io::stdout()
                .write_all(&output.stdout)
                .map_err(|error| error.to_string())?;
            std::io::stderr()
                .write_all(&output.stderr)
                .map_err(|error| error.to_string())?;
            Ok(ExitCode::SUCCESS)
        }
        other => {
            let detail = match other {
                Ok(output) => format!(
                    "worker exited {}: {}",
                    output.status,
                    String::from_utf8_lossy(&output.stderr)
                ),
                Err(error) => error,
            };
            writer
                .fail(action, &detail)
                .map_err(|error| format!("{detail}; cannot record failure: {error}"))?;
            Err(detail)
        }
    }
}

fn worker_output(
    action: JobAction,
    job: &Job,
    approve: bool,
) -> Result<std::process::Output, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let bundled = exe.with_file_name("intelligence").join("worker.py");
    let script = if bundled.is_file() {
        bundled
    } else {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../intelligence/worker.py")
    };
    if !script.is_file() {
        return Err("Worker missing. Rebuild the CLI from the SoulForge checkout.".into());
    }
    #[cfg(windows)]
    let mut cmd = Command::new("py");
    #[cfg(windows)]
    cmd.arg("-3.13");
    #[cfg(not(windows))]
    let mut cmd = Command::new("python3");
    cmd.arg("-I").arg("-X").arg("utf8").arg(script);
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
    cmd.output()
        .map_err(|e| format!("Cannot launch Python worker: {e}"))
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Action::Init { path } => soulforge_core::init_workspace(&path)
            .map(|()| {
                println!("Created workspace at {}", path.display());
                ExitCode::SUCCESS
            })
            .map_err(|error| format!("Cannot create workspace at {}: {error}", path.display())),
        Action::Validate { manifest, kind } => validate(&manifest, kind),
        Action::Import { job, source } => JobStore::import(&job.workspace, &job.id, &source)
            .map(|store| {
                println!("{}", store.manifest_path().display());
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
        Action::Status { job, json } => inspect(&job, |store| {
            let project = store.project().map_err(|error| error.to_string())?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&project).map_err(|error| error.to_string())?
                );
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
        Action::Events(job) => inspect(&job, |store| {
            let events = store.events().map_err(|error| error.to_string())?;
            println!(
                "{}",
                serde_json::to_string_pretty(&events).map_err(|error| error.to_string())?
            );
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
        Action::Draft(job) => worker(JobAction::Draft, job, false),
        Action::Verify(review) => worker(JobAction::Verify, review.job, review.approve),
        Action::Export(review) => worker(JobAction::Export, review.job, review.approve),
    };
    result.unwrap_or_else(|message| {
        eprintln!("{message}");
        ExitCode::FAILURE
    })
}

fn inspect(
    job: &Job,
    action: impl FnOnce(JobStore) -> Result<(), String>,
) -> Result<ExitCode, String> {
    let store = JobStore::open(&job.workspace, &job.id).map_err(|error| error.to_string())?;
    action(store)?;
    Ok(ExitCode::SUCCESS)
}

fn validate(path: &std::path::Path, kind: ContractKind) -> Result<ExitCode, String> {
    match kind {
        ContractKind::Job => {
            let job = JobManifest::read(path).map_err(|error| error.to_string())?;
            println!("Valid job {}", job.id());
        }
        ContractKind::Behavior => {
            let contract = BehaviorContract::read(path).map_err(|error| error.to_string())?;
            println!(
                "Valid behavior contract / {} evidence entries",
                contract.evidence().len()
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}
