//! Provisional explicit retry gate for states where the CLI did not create a worker child.
use super::JobWriter;
use crate::project::{EventData, JobAction, invalid};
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
        if project.active_action.is_some() {
            return Err(invalid("unfinished action cannot be retried"));
        }
        let records = self.store.records()?;
        if !records.last().is_some_and(|record| {
            matches!(&record.event, EventData::Failed { action: previous, message }
                if *previous == action && no_child_created(message))
        }) {
            return Err(invalid(
                "latest event is not an eligible static no-child failure",
            ));
        }
        let starts = records.iter().filter(|record| {
            matches!(record.event, EventData::Started { action: previous } if previous == action)
        }).count();
        if starts == 0 || starts >= STATIC_WORKER_MAX_STARTS {
            return Err(invalid(
                "static worker attempt budget exhausted or missing start",
            ));
        }
        // Existing start performs exact integrity, state, capacity and destination checks
        // again. In particular, no residual analysis/draft destination can be overwritten.
        self.start(action)
    }
}
