//! Version 1 interchange contracts. Parsing never executes supplied code.
use serde::{Deserialize, Serialize};
use std::{fmt, fs, io, io::Read, path::Path};

mod compatibility;
pub use compatibility::compare_observations;
mod graph;
pub(crate) use graph::path_label;
pub use graph::{
    GraphEdgesInspection, GraphPlan, adapter_registry, graph_edges_inspection, graph_plan,
};
mod app_spec;
pub use app_spec::{AppSpec, MAX_APP_SPEC_BYTES, ProposedBehavior, ProposedModule};
mod worker_outcome;
pub use worker_outcome::{
    CancellationAcknowledgement, CompletedOutput, MAX_WORKER_OUTCOME_BYTES, ResidualOutput,
    WorkerOutcome, WorkerOutcomeCode, WorkerOutcomeDiagnostic, WorkerOutcomeResult,
    WorkerRetryability,
};

pub const MAX_MANIFEST_BYTES: usize = 4096;
pub const MAX_CONTRACT_BYTES: usize = 1024 * 1024;

#[derive(Debug)]
pub enum ContractError {
    Io(io::Error),
    Json(serde_json::Error),
    Invalid(&'static str),
}

/// Machine-readable classification for a contract validation failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContractDiagnosticCode {
    ReadFailed,
    InvalidJson,
    InvalidContract,
}

/// A validation diagnostic, not a verification or approval report.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ContractDiagnostic {
    pub code: ContractDiagnosticCode,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub column: Option<usize>,
}

impl ContractError {
    pub fn diagnostic(&self) -> ContractDiagnostic {
        use serde_json::error::Category;

        let (code, line, column) = match self {
            Self::Io(_) => (ContractDiagnosticCode::ReadFailed, None, None),
            Self::Invalid(_) => (ContractDiagnosticCode::InvalidContract, None, None),
            Self::Json(error) => {
                let code = match error.classify() {
                    Category::Io => ContractDiagnosticCode::ReadFailed,
                    Category::Syntax | Category::Eof => ContractDiagnosticCode::InvalidJson,
                    Category::Data => ContractDiagnosticCode::InvalidContract,
                };
                (
                    code,
                    (error.line() > 0).then_some(error.line()),
                    (error.column() > 0).then_some(error.column()),
                )
            }
        };
        ContractDiagnostic {
            code,
            message: self.to_string(),
            line,
            column,
        }
    }
}

impl fmt::Display for ContractError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => error.fmt(formatter),
            Self::Json(error) => error.fmt(formatter),
            Self::Invalid(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for ContractError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Invalid(_) => None,
        }
    }
}

impl From<io::Error> for ContractError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for ContractError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

fn read_regular_file(path: &Path, limit: usize) -> Result<Vec<u8>, ContractError> {
    if !fs::symlink_metadata(path)?.file_type().is_file() {
        return Err(ContractError::Invalid("expected a regular file"));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// An analysis job with fixed local paths and both required permissions.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawJobManifest", into = "RawJobManifest")]
pub struct JobManifest {
    id: String,
}

impl JobManifest {
    pub fn new(id: impl Into<String>) -> Result<Self, ContractError> {
        let id = id.into();
        let bytes = id.as_bytes();
        if bytes.is_empty()
            || bytes.len() > 48
            || !bytes[0].is_ascii_lowercase() && !bytes[0].is_ascii_digit()
            || !bytes.iter().all(|byte| {
                byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'_' | b'-')
            })
        {
            return Err(ContractError::Invalid("invalid id"));
        }
        Ok(Self { id })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, ContractError> {
        if bytes.len() > MAX_MANIFEST_BYTES {
            return Err(ContractError::Invalid("manifest exceeds 4096 bytes"));
        }
        Ok(serde_json::from_slice(bytes)?)
    }

    pub fn read(path: &Path) -> Result<Self, ContractError> {
        Self::from_json(&read_regular_file(path, MAX_MANIFEST_BYTES)?)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawJobManifest {
    version: String,
    id: String,
    operation: String,
    input: String,
    output: String,
    permissions: Vec<String>,
}

impl TryFrom<RawJobManifest> for JobManifest {
    type Error = ContractError;

    fn try_from(raw: RawJobManifest) -> Result<Self, Self::Error> {
        for (valid, message) in [
            (raw.version == "1", "invalid version"),
            (raw.operation == "analyze", "invalid operation"),
            (raw.input == "source.py", "invalid input"),
            (raw.output == "analysis.json", "invalid output"),
            (
                raw.permissions == ["read-input", "write-report"],
                "invalid permissions",
            ),
        ] {
            if !valid {
                return Err(ContractError::Invalid(message));
            }
        }
        Self::new(raw.id)
    }
}

impl From<JobManifest> for RawJobManifest {
    fn from(job: JobManifest) -> Self {
        Self {
            version: "1".into(),
            id: job.id,
            operation: "analyze".into(),
            input: "source.py".into(),
            output: "analysis.json".into(),
            permissions: vec!["read-input".into(), "write-report".into()],
        }
    }
}

/// A reviewed-output draft, not proof that verification or approval occurred.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawBehaviorContract", into = "RawBehaviorContract")]
pub struct BehaviorContract {
    raw: RawBehaviorContract,
}

impl BehaviorContract {
    pub fn expected_stdout(&self) -> &str {
        &self.raw.stdout
    }

    pub fn evidence(&self) -> &[OutputEvidence] {
        &self.raw.evidence
    }

    pub fn source_sha256(&self) -> &str {
        &self.raw.source_sha256
    }

    pub fn rust_sha256(&self) -> &str {
        &self.raw.rust_sha256
    }

    pub fn from_json(bytes: &[u8]) -> Result<Self, ContractError> {
        if bytes.len() > MAX_CONTRACT_BYTES {
            return Err(ContractError::Invalid("behavior contract exceeds 1 MiB"));
        }
        Ok(serde_json::from_slice(bytes)?)
    }

    pub fn read(path: &Path) -> Result<Self, ContractError> {
        Self::from_json(&read_regular_file(path, MAX_CONTRACT_BYTES)?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputEvidence {
    line: u32,
    stdout: String,
}

impl OutputEvidence {
    pub fn line(&self) -> u32 {
        self.line
    }

    pub fn stdout(&self) -> &str {
        &self.stdout
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBehaviorContract {
    version: String,
    target: String,
    stdout: String,
    stderr: String,
    exit_code: i32,
    evidence: Vec<OutputEvidence>,
    source_sha256: String,
    rust_sha256: String,
}

impl TryFrom<RawBehaviorContract> for BehaviorContract {
    type Error = ContractError;

    fn try_from(raw: RawBehaviorContract) -> Result<Self, Self::Error> {
        let digest = |text: &str| {
            text.len() == 64
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        };
        for (valid, message) in [
            (raw.version == "1", "invalid version"),
            (raw.target == "linux-utf8", "invalid target"),
            (raw.exit_code == 0, "invalid exit_code"),
            (raw.stderr.is_empty(), "invalid stderr"),
            (digest(&raw.source_sha256), "invalid source_sha256"),
            (digest(&raw.rust_sha256), "invalid rust_sha256"),
            (
                !raw.evidence.is_empty() && raw.evidence.iter().all(|row| row.line > 0),
                "expected evidence with positive source lines",
            ),
            (
                raw.evidence
                    .iter()
                    .map(|row| row.stdout.as_str())
                    .collect::<String>()
                    == raw.stdout,
                "evidence stdout differs from contract stdout",
            ),
        ] {
            if !valid {
                return Err(ContractError::Invalid(message));
            }
        }
        Ok(Self { raw })
    }
}

impl From<BehaviorContract> for RawBehaviorContract {
    fn from(contract: BehaviorContract) -> Self {
        contract.raw
    }
}
