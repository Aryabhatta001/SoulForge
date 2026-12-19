//! Project identity, inventory IR and the persisted job state machine.
use crate::contracts::JobManifest;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io;

pub(crate) fn invalid(message: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.to_string())
}

pub fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(crate) fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSnapshot {
    pub path: String,
    pub sha256: String,
    pub bytes: u64,
    pub lines: u32,
}

impl SourceSnapshot {
    pub fn from_bytes(bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > 1024 * 1024 {
            return Err(invalid("source exceeds 1 MiB"));
        }
        std::str::from_utf8(bytes).map_err(invalid)?;
        Ok(Self {
            path: "source.py".into(),
            sha256: sha256(bytes),
            bytes: bytes.len() as u64,
            lines: bytes
                .iter()
                .enumerate()
                .filter(|(index, byte)| {
                    **byte == b'\n' || **byte == b'\r' && bytes.get(index + 1) != Some(&b'\n')
                })
                .count() as u32
                + 1,
        })
    }

    pub(crate) fn validate(&self) -> io::Result<()> {
        if self.path != "source.py"
            || !is_digest(&self.sha256)
            || self.bytes > 1024 * 1024
            || self.lines == 0
            || self.lines as u64 > self.bytes + 1
        {
            return Err(invalid("invalid source snapshot"));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SymbolKind {
    FunctionDef,
    AsyncFunctionDef,
    ClassDef,
    Import,
    ImportFrom,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IrSymbol {
    pub id: u32,
    pub kind: SymbolKind,
    pub name: String,
    pub line: u32,
}

/// An inventory IR, not a complete Python semantic or executable representation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectIr {
    pub version: String,
    pub job_id: String,
    pub language: String,
    pub source: SourceSnapshot,
    pub symbols: Vec<IrSymbol>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Analysis {
    job: JobManifest,
    sha256: String,
    symbols: Vec<AnalysisSymbol>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnalysisSymbol {
    kind: SymbolKind,
    name: String,
    line: u32,
}

impl ProjectIr {
    pub fn from_analysis(job_id: &str, source: &SourceSnapshot, bytes: &[u8]) -> io::Result<Self> {
        if bytes.len() > 16_000_000 {
            return Err(invalid("analysis exceeds 16 MB"));
        }
        let analysis: Analysis = serde_json::from_slice(bytes).map_err(invalid)?;
        if analysis.job.id() != job_id || analysis.sha256 != source.sha256 {
            return Err(invalid(
                "analysis does not match the imported source and job",
            ));
        }
        let ir = Self {
            version: "1".into(),
            job_id: job_id.into(),
            language: "python".into(),
            source: source.clone(),
            symbols: analysis
                .symbols
                .into_iter()
                .enumerate()
                .map(|(index, symbol)| IrSymbol {
                    id: index as u32,
                    kind: symbol.kind,
                    name: symbol.name,
                    line: symbol.line,
                })
                .collect(),
        };
        ir.validate(job_id, source)?;
        Ok(ir)
    }

    pub fn validate(&self, job_id: &str, source: &SourceSnapshot) -> io::Result<()> {
        source.validate()?;
        JobManifest::new(job_id).map_err(invalid)?;
        if self.version != "1"
            || self.job_id != job_id
            || self.language != "python"
            || &self.source != source
        {
            return Err(invalid("IR identity differs from the project"));
        }
        for (index, symbol) in self.symbols.iter().enumerate() {
            if symbol.id as usize != index
                || symbol.line == 0
                || symbol.line > source.lines
                || symbol.name.is_empty()
            {
                return Err(invalid("invalid IR symbol identity or source location"));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Imported,
    Analyzed,
    Drafted,
    Verified,
    Exported,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobAction {
    Analyze,
    Draft,
    Verify,
    Export,
}

impl JobState {
    pub fn after(self, action: JobAction) -> io::Result<Self> {
        use JobAction as A;
        use JobState as S;
        match (self, action) {
            (S::Imported, A::Analyze) => Ok(S::Analyzed),
            (S::Analyzed, A::Draft) => Ok(S::Drafted),
            (S::Drafted | S::Verified, A::Verify) => Ok(S::Verified),
            (S::Exported, A::Verify) => Ok(S::Exported),
            (S::Drafted | S::Verified, A::Export) => Ok(S::Exported),
            _ => Err(invalid(format!(
                "cannot {action:?} a job in state {self:?}"
            ))),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    Analysis,
    Rust,
    Cargo,
    Contract,
    Archive,
}

impl ArtifactKind {
    pub fn path(self) -> &'static str {
        match self {
            Self::Analysis => "analysis.json",
            Self::Rust => "draft/src/main.rs",
            Self::Cargo => "draft/Cargo.toml",
            Self::Contract => "draft/contract.json",
            Self::Archive => "verified.zip",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactSnapshot {
    pub kind: ArtifactKind,
    pub sha256: String,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationReport {
    pub status: String,
    pub images: Vec<String>,
    pub stdout_sha256: String,
    pub source_sha256: String,
    pub rust_sha256: String,
    pub python_container_ms: f64,
    pub rust_build_and_run_container_ms: f64,
}

impl VerificationReport {
    pub(crate) fn validate(
        &self,
        source: &SourceSnapshot,
        rust: &ArtifactSnapshot,
    ) -> io::Result<()> {
        if self.status != "passed"
            || self.images != ["python:3.13-slim", "rust:1.90-slim"]
            || self.source_sha256 != source.sha256
            || self.rust_sha256 != rust.sha256
            || !is_digest(&self.stdout_sha256)
            || !self.python_container_ms.is_finite()
            || self.python_container_ms < 0.0
            || !self.rust_build_and_run_container_ms.is_finite()
            || self.rust_build_and_run_container_ms < 0.0
        {
            return Err(invalid("verification report does not match the project"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum EventData {
    Imported {
        source: SourceSnapshot,
    },
    Adopted {
        source: SourceSnapshot,
        state: JobState,
        artifacts: Vec<ArtifactSnapshot>,
        ir: Option<ProjectIr>,
    },
    Started {
        action: JobAction,
    },
    Succeeded {
        action: JobAction,
        artifacts: Vec<ArtifactSnapshot>,
        ir: Option<ProjectIr>,
        verification: Option<VerificationReport>,
    },
    Failed {
        action: JobAction,
        message: String,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobEvent {
    pub version: String,
    pub sequence: u64,
    pub timestamp_ms: u64,
    pub job_id: String,
    pub event: EventData,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Project {
    pub version: String,
    pub id: String,
    pub source: SourceSnapshot,
    pub state: JobState,
    pub active_action: Option<JobAction>,
    pub revision: u64,
    pub last_error: Option<String>,
    pub artifacts: Vec<ArtifactSnapshot>,
    pub ir: Option<ProjectIr>,
    pub verification: Option<VerificationReport>,
}

impl Project {
    pub fn replay(job_id: &str, events: &[JobEvent]) -> io::Result<Self> {
        JobManifest::new(job_id).map_err(invalid)?;
        let first = events
            .first()
            .ok_or_else(|| invalid("job journal has no committed records"))?;
        let (source, state, artifacts, ir) = match &first.event {
            EventData::Imported { source } => (source, JobState::Imported, vec![], None),
            EventData::Adopted {
                source,
                state,
                artifacts,
                ir,
            } => {
                if matches!(state, JobState::Verified | JobState::Exported) {
                    return Err(invalid("adoption cannot establish verification"));
                }
                (source, *state, artifacts.clone(), ir.clone())
            }
            _ => return Err(invalid("journal must begin with import or adoption")),
        };
        source.validate()?;
        let mut project = Self {
            version: "1".into(),
            id: job_id.into(),
            source: source.clone(),
            state,
            active_action: None,
            revision: 0,
            last_error: None,
            artifacts,
            ir,
            verification: None,
        };
        project.validate_artifacts()?;
        for (index, entry) in events.iter().enumerate() {
            if entry.version != "1" || entry.job_id != job_id || entry.sequence != index as u64 + 1
            {
                return Err(invalid(
                    "journal version, identity or sequence is inconsistent",
                ));
            }
            if index != 0 {
                project.apply(&entry.event)?;
            }
            project.revision = entry.sequence;
        }
        Ok(project)
    }

    fn apply(&mut self, event: &EventData) -> io::Result<()> {
        match event {
            EventData::Started { action } => {
                if self.active_action.is_some() {
                    return Err(invalid("job already has an unfinished action"));
                }
                self.state.after(*action)?;
                self.active_action = Some(*action);
                self.last_error = None;
            }
            EventData::Failed { action, message } => {
                if self.active_action != Some(*action) || message.chars().count() > 2048 {
                    return Err(invalid("failure does not match the active action"));
                }
                self.active_action = None;
                self.last_error = Some(message.clone());
            }
            EventData::Succeeded {
                action,
                artifacts,
                ir,
                verification,
            } => {
                if self.active_action != Some(*action) {
                    return Err(invalid("completion does not match the active action"));
                }
                let expected: &[ArtifactKind] = match action {
                    JobAction::Analyze => &[ArtifactKind::Analysis],
                    JobAction::Draft => &[
                        ArtifactKind::Rust,
                        ArtifactKind::Cargo,
                        ArtifactKind::Contract,
                    ],
                    JobAction::Verify => &[],
                    JobAction::Export => &[ArtifactKind::Archive],
                };
                if artifacts
                    .iter()
                    .map(|artifact| artifact.kind)
                    .collect::<Vec<_>>()
                    != expected
                    || ir.is_some() != (*action == JobAction::Analyze)
                    || verification.is_some() != (*action == JobAction::Verify)
                {
                    return Err(invalid("completion has the wrong artifacts or reports"));
                }
                self.state = self.state.after(*action)?;
                self.active_action = None;
                self.artifacts.extend(artifacts.clone());
                if let Some(ir) = ir {
                    self.ir = Some(ir.clone());
                }
                if let Some(report) = verification {
                    self.verification = Some(report.clone());
                }
                self.validate_artifacts()?;
            }
            _ => {
                return Err(invalid(
                    "import/adoption is only valid at the start of the journal",
                ));
            }
        }
        Ok(())
    }

    fn validate_artifacts(&self) -> io::Result<()> {
        let expected: &[ArtifactKind] = match self.state {
            JobState::Imported => &[],
            JobState::Analyzed => &[ArtifactKind::Analysis],
            JobState::Drafted | JobState::Verified => &[
                ArtifactKind::Analysis,
                ArtifactKind::Rust,
                ArtifactKind::Cargo,
                ArtifactKind::Contract,
            ],
            JobState::Exported => &[
                ArtifactKind::Analysis,
                ArtifactKind::Rust,
                ArtifactKind::Cargo,
                ArtifactKind::Contract,
                ArtifactKind::Archive,
            ],
        };
        if self
            .artifacts
            .iter()
            .map(|artifact| artifact.kind)
            .collect::<Vec<_>>()
            != expected
        {
            return Err(invalid("project artifact set does not match its state"));
        }
        for artifact in &self.artifacts {
            if !is_digest(&artifact.sha256) || artifact.bytes > 16_000_000 {
                return Err(invalid("invalid artifact snapshot"));
            }
        }
        if let Some(ir) = &self.ir {
            ir.validate(&self.id, &self.source)?;
        }
        if self.ir.is_some() != (self.state != JobState::Imported) {
            return Err(invalid("project IR does not match its state"));
        }
        if let Some(report) = &self.verification {
            let rust = self
                .artifacts
                .iter()
                .find(|artifact| artifact.kind == ArtifactKind::Rust)
                .ok_or_else(|| invalid("verification has no Rust artifact"))?;
            report.validate(&self.source, rust)?;
        }
        if self.state == JobState::Verified && self.verification.is_none() {
            return Err(invalid("verified state has no verification report"));
        }
        Ok(())
    }
}
