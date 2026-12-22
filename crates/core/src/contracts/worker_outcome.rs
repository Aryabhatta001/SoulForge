//! Draft worker outcome records; validating one is not runtime authority.
use super::{ContractError, JobManifest, read_regular_file};
use crate::project::JobAction;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use serde_json::value::RawValue;
use std::{num::NonZeroU32, path::Path};

pub const MAX_WORKER_OUTCOME_BYTES: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompletedOutput {
    ArtifactCandidate,
    VerificationReport,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResidualOutput {
    None,
    Partial,
    Unknown,
}

/// Only descriptive. Never grants permission to retry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerRetryability {
    NotRetryable,
    AfterReview,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerOutcomeCode {
    UnsupportedSource,
    InvalidInput,
    RunnerUnavailable,
    CompileFailed,
    BehaviorMismatch,
    TimedOut,
    Internal,
}

/// Deliberately excludes messages, paths, source snippets and raw streams.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkerOutcomeDiagnostic {
    pub code: WorkerOutcomeCode,
    #[serde(
        default,
        deserialize_with = "deserialize_diagnostic_line",
        skip_serializing_if = "Option::is_none"
    )]
    pub line: Option<NonZeroU32>,
}

fn deserialize_diagnostic_line<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<NonZeroU32>, D::Error> {
    Option::<Box<RawValue>>::deserialize(deserializer)?
        .map(|raw| {
            parse_exact_diagnostic_line(raw.get()).ok_or_else(|| {
                D::Error::custom("worker diagnostic line must be an integer from 1 to 4294967295")
            })
        })
        .transpose()
}

pub(super) fn parse_exact_diagnostic_line(text: &str) -> Option<NonZeroU32> {
    let (significand, exponent) = match text.split_once(['e', 'E']) {
        Some((significand, exponent)) => (significand, exponent.parse::<i64>().ok()?),
        None => (text, 0),
    };
    let (whole, fraction) = significand.split_once('.').unwrap_or((significand, ""));
    let digits = whole.bytes().chain(fraction.bytes());
    if whole.is_empty() || !digits.clone().all(|digit| digit.is_ascii_digit()) {
        return None;
    }

    // JSON Schema integers are mathematical, not lexical. Track the decimal
    // position exactly so f64 rounding cannot erase a non-zero fraction.
    let first = digits.clone().position(|digit| digit != b'0')?;
    let last = digits
        .clone()
        .enumerate()
        .filter_map(|(index, digit)| (digit != b'0').then_some(index))
        .last()?;
    let decimal = i64::try_from(whole.len()).ok()?.checked_add(exponent)?;
    if decimal <= i64::try_from(last).ok()? {
        return None;
    }
    let width = usize::try_from(decimal.checked_sub(i64::try_from(first).ok()?)?).ok()?;
    if !(1..=10).contains(&width) {
        return None;
    }
    let value = digits
        .skip(first)
        .chain(std::iter::repeat_n(b'0', width))
        .take(width)
        .try_fold(0_u32, |value, digit| {
            value.checked_mul(10)?.checked_add(u32::from(digit - b'0'))
        })?;
    NonZeroU32::new(value)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CancellationAcknowledgement {
    OwnedChildrenStopped,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum WorkerOutcomeResult {
    Completed {
        output: CompletedOutput,
    },
    Failed {
        diagnostic: WorkerOutcomeDiagnostic,
        output: ResidualOutput,
        retryability: WorkerRetryability,
    },
    Cancelled {
        request_id: String,
        acknowledgement: CancellationAcknowledgement,
        output: ResidualOutput,
    },
}

impl<'de> Deserialize<'de> for WorkerOutcomeResult {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(rename_all = "snake_case")]
        enum Status {
            Completed,
            Failed,
            Cancelled,
        }

        #[derive(Deserialize)]
        struct Tag {
            status: Status,
        }

        // Serde's normal internally tagged enum buffers numbers before it
        // reaches the diagnostic. Keep the JSON intact until the field reader
        // can test the exact decimal spelling.
        let raw = Box::<RawValue>::deserialize(deserializer)?;
        let text = raw.get();
        match serde_json::from_str::<Tag>(text)
            .map_err(D::Error::custom)?
            .status
        {
            Status::Completed => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Wire {
                    #[serde(rename = "status")]
                    _status: Status,
                    output: CompletedOutput,
                }
                let wire: Wire = serde_json::from_str(text).map_err(D::Error::custom)?;
                Ok(Self::Completed {
                    output: wire.output,
                })
            }
            Status::Failed => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Wire {
                    #[serde(rename = "status")]
                    _status: Status,
                    diagnostic: WorkerOutcomeDiagnostic,
                    output: ResidualOutput,
                    retryability: WorkerRetryability,
                }
                let wire: Wire = serde_json::from_str(text).map_err(D::Error::custom)?;
                Ok(Self::Failed {
                    diagnostic: wire.diagnostic,
                    output: wire.output,
                    retryability: wire.retryability,
                })
            }
            Status::Cancelled => {
                #[derive(Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Wire {
                    #[serde(rename = "status")]
                    _status: Status,
                    request_id: String,
                    acknowledgement: CancellationAcknowledgement,
                    output: ResidualOutput,
                }
                let wire: Wire = serde_json::from_str(text).map_err(D::Error::custom)?;
                Ok(Self::Cancelled {
                    request_id: wire.request_id,
                    acknowledgement: wire.acknowledgement,
                    output: wire.output,
                })
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawWorkerOutcome")]
pub struct WorkerOutcome {
    version: String,
    job_id: String,
    run_id: String,
    action: JobAction,
    outcome: WorkerOutcomeResult,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWorkerOutcome {
    version: String,
    job_id: String,
    run_id: String,
    action: JobAction,
    outcome: WorkerOutcomeResult,
}

fn valid_token(token: &str) -> bool {
    token.len() == 32
        && token
            .bytes()
            .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
}

impl TryFrom<RawWorkerOutcome> for WorkerOutcome {
    type Error = ContractError;

    fn try_from(raw: RawWorkerOutcome) -> Result<Self, Self::Error> {
        if raw.version != "1" {
            return Err(ContractError::Invalid("unsupported worker outcome version"));
        }
        JobManifest::new(&raw.job_id)?;
        if !valid_token(&raw.run_id) {
            return Err(ContractError::Invalid("invalid worker run ID"));
        }
        match &raw.outcome {
            WorkerOutcomeResult::Completed { output }
                if (*output == CompletedOutput::VerificationReport)
                    != (raw.action == JobAction::Verify) =>
            {
                return Err(ContractError::Invalid(
                    "worker output does not match the action",
                ));
            }
            WorkerOutcomeResult::Cancelled { request_id, .. } if !valid_token(request_id) => {
                return Err(ContractError::Invalid("invalid cancellation request ID"));
            }
            _ => {}
        }
        Ok(Self {
            version: raw.version,
            job_id: raw.job_id,
            run_id: raw.run_id,
            action: raw.action,
            outcome: raw.outcome,
        })
    }
}

impl WorkerOutcome {
    pub fn from_json(bytes: &[u8]) -> Result<Self, ContractError> {
        if bytes.len() > MAX_WORKER_OUTCOME_BYTES {
            return Err(ContractError::Invalid("worker outcome exceeds 4096 bytes"));
        }
        Ok(serde_json::from_slice(bytes)?)
    }

    pub fn read(path: &Path) -> Result<Self, ContractError> {
        Self::from_json(&read_regular_file(path, MAX_WORKER_OUTCOME_BYTES)?)
    }

    pub fn job_id(&self) -> &str {
        &self.job_id
    }

    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    pub fn action(&self) -> JobAction {
        self.action
    }

    pub fn outcome(&self) -> &WorkerOutcomeResult {
        &self.outcome
    }

    /// Match a record to identities issued by a caller, not supplied by the worker itself.
    pub fn ensure_identity(
        &self,
        job_id: &str,
        run_id: &str,
        action: JobAction,
    ) -> Result<(), ContractError> {
        if self.job_id != job_id || self.run_id != run_id || self.action != action {
            return Err(ContractError::Invalid(
                "worker outcome does not match the expected job, run and action",
            ));
        }
        Ok(())
    }

    /// Check the request identity as well. This does not check process liveness.
    pub fn ensure_cancellation_request(&self, request_id: &str) -> Result<(), ContractError> {
        match &self.outcome {
            WorkerOutcomeResult::Cancelled {
                request_id: reported,
                ..
            } if reported == request_id => Ok(()),
            _ => Err(ContractError::Invalid(
                "worker outcome does not acknowledge the expected cancellation request",
            )),
        }
    }
}
