use clap::{Args, Parser, Subcommand, ValueEnum};
use soulforge_core::contracts::{BehaviorContract, JobManifest};
use std::{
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
    /// Create a static inventory without executing the input
    Analyze(Job),
    /// Translate supported string programs into a Rust source draft
    Draft(Job),
    /// Compare Python and Rust output in disposable Linux containers
    Verify(Review),
    /// Reverify and package the reviewed Rust project and reports
    Export(Review),
}

fn worker(action: Action) -> Result<ExitCode, String> {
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
    cmd.arg("-I").arg(script);
    let export = matches!(action, Action::Export(_));
    let job = match action {
        Action::Init { .. } | Action::Validate { .. } => unreachable!(),
        Action::Import { job, source } => {
            cmd.arg("import").arg(&job.id).arg(source);
            job
        }
        Action::Analyze(job) => {
            cmd.arg("analyze").arg(&job.id);
            job
        }
        Action::Draft(job) => {
            cmd.arg("draft").arg(&job.id);
            job
        }
        Action::Verify(review) | Action::Export(review) => {
            cmd.arg(if export { "export" } else { "verify" })
                .arg(&review.job.id);
            if review.approve {
                cmd.arg("--approve");
            }
            review.job
        }
    };
    cmd.arg("--workspace").arg(job.workspace);
    let status = cmd
        .status()
        .map_err(|e| format!("Cannot launch Python worker: {e}"))?;
    Ok(if status.success() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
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
        other => worker(other),
    };
    result.unwrap_or_else(|message| {
        eprintln!("{message}");
        ExitCode::FAILURE
    })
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
