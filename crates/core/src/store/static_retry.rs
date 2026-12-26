//! Provisional explicit retry gate for states where the CLI did not create a worker child.
use super::{JobStore, JobWriter, directory, exists};
use crate::project::{EventData, JobAction, JobEvent, JobState, Project, invalid};
use serde::Serialize;
use std::io;

/// First start plus two explicitly reviewed retries; counts committed starts within a job.
pub const STATIC_WORKER_MAX_STARTS: usize = 3;

// Exact safe diagnostics emitted before a worker child is created by the new launcher.
// Older launch/wait classifications, child exits and supplied outcome reports do not qualify.
fn no_child_created(message: &str) -> bool {
    matches!(
        message,
        "[worker_spawn_failed] Cannot spawn Python worker (NotFound)"
            | "[worker_spawn_failed] Cannot spawn Python worker (PermissionDenied)"
            | "[worker_missing] Worker missing. Rebuild the CLI from the SoulForge checkout."
    )
}

fn is_static(action: JobAction) -> bool {
    matches!(action, JobAction::Analyze | JobAction::Draft)
}

/// A point-in-time observation; never an execution permit or authentication proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RetryDisposition {
    LockObserved,
    JournalChanged,
    UnfinishedAction,
    NotEligibleFailure,
    AttemptBudgetExhausted,
    OutputAlreadyExists,
    StartPreconditionBlocked,
    EligibleForReview,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct StaticRetryPlan {
    pub version: &'static str,
    pub kind: &'static str,
    pub authority: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub source_sha256: String,
    pub state: JobState,
    pub action: JobAction,
    pub starts: usize,
    pub maximum_starts: usize,
    pub remaining_starts: usize,
    pub disposition: RetryDisposition,
}

fn count_starts(records: &[JobEvent], action: JobAction) -> usize {
    records.iter().filter(|record| {
        matches!(record.event, EventData::Started { action: previous } if previous == action)
    }).count()
}

fn retry_disposition(
    project: &Project,
    records: &[JobEvent],
    action: JobAction,
) -> RetryDisposition {
    if project.active_action.is_some() {
        return RetryDisposition::UnfinishedAction;
    }
    if !is_static(action)
        || !records.last().is_some_and(|record| {
            matches!(&record.event, EventData::Failed { action: previous, message }
            if *previous == action && no_child_created(message))
        })
    {
        return RetryDisposition::NotEligibleFailure;
    }
    let starts = count_starts(records, action);
    if starts == 0 || starts >= STATIC_WORKER_MAX_STARTS {
        return RetryDisposition::AttemptBudgetExhausted;
    }
    RetryDisposition::EligibleForReview
}

impl JobStore {
    /// No lock acquisition or change, no process query, no interpreter launch.
    /// The actual retry repeats all checks under the exclusive writer lock.
    pub fn static_retry_plan(&self, action: JobAction) -> io::Result<StaticRetryPlan> {
        if !is_static(action) {
            return Err(invalid("static analyze/draft action required"));
        }
        let root = self.project.join(".soulforge");
        directory(&root)?;
        let lock = root.join("lock");
        let locked_at_start = exists(&lock)?;
        let records = self.records()?;
        let project = Project::replay(&self.id, &records)?;
        self.check_integrity(&project)?;
        let starts = count_starts(&records, action);
        let mut disposition = retry_disposition(&project, &records, action);
        if disposition == RetryDisposition::EligibleForReview {
            disposition = match self.check_start(&project, action) {
                Ok(()) => disposition,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                    RetryDisposition::OutputAlreadyExists
                }
                Err(_) => RetryDisposition::StartPreconditionBlocked,
            };
        }
        // A completed concurrent append can race a read without an observed lock.
        // Recheck exact committed events; never claim eligibility for a changed snapshot.
        let latest = self.records()?;
        if locked_at_start || exists(&lock)? {
            disposition = RetryDisposition::LockObserved;
        } else if latest != records {
            disposition = RetryDisposition::JournalChanged;
        }
        Ok(StaticRetryPlan {
            version: "1",
            kind: "static_retry_plan",
            authority: "none",
            job_id: project.id,
            revision: project.revision,
            source_sha256: project.source.sha256,
            state: project.state,
            action,
            starts,
            maximum_starts: STATIC_WORKER_MAX_STARTS,
            remaining_starts: STATIC_WORKER_MAX_STARTS.saturating_sub(starts),
            disposition,
        })
    }
}

impl JobWriter {
    /// Normal CLI static entry point. Further attempts require the separate reviewed retry.
    /// Verify/export keep their existing lifecycle (not part of this draft policy).
    pub fn start_worker_action(&self, action: JobAction) -> io::Result<()> {
        if is_static(action) {
            self.store.project()?;
            if self.store.records()?.iter().any(|record| {
                matches!(record.event, EventData::Started { action: previous } if previous == action)
            }) {
                return Err(invalid(
                    "static worker already started; only eligible no-child failures may use retry-static after review",
                ));
            }
        }
        self.start(action)
    }

    /// Check explicit approval and exact current state under the existing exclusive writer lock.
    /// The journal is trusted local evidence, not authentication or process-tree proof.
    /// This never clears locks/output, retries a previously started child, or resumes execution.
    pub fn start_reviewed_static_retry(
        &self,
        action: JobAction,
        approve: bool,
        revision: u64,
        source_sha256: &str,
    ) -> io::Result<()> {
        if !approve || !is_static(action) {
            return Err(invalid(
                "explicit approval and static analyze/draft action required",
            ));
        }
        let project = self.store.project()?;
        if project.revision != revision || project.source.sha256 != source_sha256 {
            return Err(invalid(
                "reviewed revision or source digest differs from current job",
            ));
        }
        let records = self.store.records()?;
        match retry_disposition(&project, &records, action) {
            RetryDisposition::EligibleForReview => {}
            RetryDisposition::UnfinishedAction => {
                return Err(invalid("unfinished action cannot be retried"));
            }
            RetryDisposition::NotEligibleFailure => {
                return Err(invalid(
                    "latest event is not an eligible static no-child failure",
                ));
            }
            RetryDisposition::AttemptBudgetExhausted => {
                return Err(invalid(
                    "static worker attempt budget exhausted or missing start",
                ));
            }
            _ => return Err(invalid("static retry observation is not eligible")),
        }
        // Existing start performs exact integrity, state, capacity and destination checks
        // again. In particular, no residual analysis/draft destination can be overwritten.
        self.start(action)
    }
}
