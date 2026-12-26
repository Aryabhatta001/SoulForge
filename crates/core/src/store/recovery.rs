//! Read-only observations and explicitly reviewed fresh-source recovery. Never clears preexisting locks or adopts output.
use super::{JobStore, directory, exists, read_file};
use crate::project::{
    ArtifactKind, EventData, JobAction, JobState, Project, SourceSnapshot, invalid,
};
use serde::Serialize;
use std::{io, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UncommittedOutput {
    AnalysisDirectory,
    DraftDirectory,
    Archive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RecoveryRecommendation {
    NoIssueObserved,
    ReviewLock,
    UseFreshJob,
    ReviewFailure,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RecordedFailure {
    pub action: JobAction,
    pub message: String,
}

/// A filesystem observation, not permission to start work or remove a lock.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RecoveryPlan {
    pub version: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub state: JobState,
    pub unfinished_action: Option<JobAction>,
    pub recorded_failure: Option<RecordedFailure>,
    pub lock_observed: bool,
    pub uncommitted_outputs: Vec<UncommittedOutput>,
    pub recommendation: RecoveryRecommendation,
}

impl JobStore {
    pub fn recovery_plan(&self) -> io::Result<RecoveryPlan> {
        let journal_root = self.project.join(".soulforge");
        directory(&journal_root)?;
        let lock = journal_root.join("lock");
        let lock_at_start = exists(&lock)?;
        let events = self.records()?;
        let project = Project::replay(&self.id, &events)?;
        self.check_integrity(&project)?;
        let recorded_failure = match events.last().map(|record| &record.event) {
            Some(EventData::Failed { action, message }) => Some(RecordedFailure {
                action: *action,
                message: message.clone(),
            }),
            _ => None,
        };

        let mut uncommitted_outputs = Vec::new();
        if exists(&self.artifacts)? {
            directory(&self.artifacts)?;
            let committed = |kind| {
                project
                    .artifacts
                    .iter()
                    .any(|artifact| artifact.kind == kind)
            };
            // These are the same destination slots that can block writer.start.
            // Check presence only; do not inspect or trust uncommitted contents.
            if !committed(ArtifactKind::Analysis) {
                uncommitted_outputs.push(UncommittedOutput::AnalysisDirectory);
            }
            if !committed(ArtifactKind::Rust) && exists(&self.artifacts.join("draft"))? {
                uncommitted_outputs.push(UncommittedOutput::DraftDirectory);
            }
            if !committed(ArtifactKind::Archive) && exists(&self.artifacts.join("verified.zip"))? {
                uncommitted_outputs.push(UncommittedOutput::Archive);
            }
        }

        let lock_at_end = exists(&lock)?;
        let lock_observed = lock_at_start || lock_at_end;
        let recommendation = if lock_observed {
            RecoveryRecommendation::ReviewLock
        } else if project.active_action.is_some() || !uncommitted_outputs.is_empty() {
            RecoveryRecommendation::UseFreshJob
        } else if recorded_failure.is_some() {
            RecoveryRecommendation::ReviewFailure
        } else {
            RecoveryRecommendation::NoIssueObserved
        };
        Ok(RecoveryPlan {
            version: "1",
            job_id: project.id,
            revision: project.revision,
            state: project.state,
            unfinished_action: project.active_action,
            recorded_failure,
            lock_observed,
            uncommitted_outputs,
            recommendation,
        })
    }
}

/// A new imported job, not a resumed action or a process termination receipt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FreshRecoveryReceipt {
    pub version: &'static str,
    pub kind: &'static str,
    pub previous_job_id: String,
    pub previous_revision: u64,
    pub new_job_id: String,
    pub new_revision: u64,
    pub source_sha256: String,
    pub previous_process_state: &'static str,
    pub execution_started: bool,
}

impl JobStore {
    /// Copy only the reviewed committed input into a distinct new job.
    /// The old journal, artifacts and any preexisting lock remain untouched.
    /// Never executes source, stops processes, adopts outputs or authorizes resume.
    pub fn recover_fresh(
        workspace: &Path,
        previous_id: &str,
        new_id: &str,
        approve: bool,
        revision: u64,
        source_sha256: &str,
    ) -> io::Result<FreshRecoveryReceipt> {
        if !approve || previous_id == new_id {
            return Err(invalid(
                "explicit approval and a distinct new job ID required",
            ));
        }
        let previous = Self::open(workspace, previous_id)?;
        let new = Self::location(workspace, new_id)?;
        if exists(&new.project)? || exists(&new.artifacts)? {
            return Err(invalid("fresh recovery destination already exists"));
        }
        let observed = previous.recovery_plan()?;
        if !matches!(
            observed.recommendation,
            RecoveryRecommendation::UseFreshJob | RecoveryRecommendation::ReviewFailure
        ) {
            return Err(invalid(
                "recovery requires an unlocked job with observed unfinished work or failure",
            ));
        }
        // Reserve the same native writer lock, never clear a preexisting lock.
        let _writer = previous.writer()?;
        let project = previous.project()?;
        if observed.revision != revision
            || project.revision != revision
            || project.source.sha256 != source_sha256
        {
            return Err(invalid(
                "reviewed revision or source digest differs from current job",
            ));
        }
        // Read once and verify the exact bytes that will be copied. Do not reopen
        // the source inside the destination importer after checking its digest.
        let bytes = read_file(&previous.project.join("source.py"), 1024 * 1024)?;
        if SourceSnapshot::from_bytes(&bytes)? != project.source {
            return Err(invalid("reviewed source changed before recovery copy"));
        }
        if exists(&new.artifacts)? {
            return Err(invalid(
                "fresh recovery artifact destination already exists",
            ));
        }
        // import_bytes uses create_dir/create_new: no replacement of a job.
        let new = new.import_bytes(&bytes)?;
        Ok(FreshRecoveryReceipt {
            version: "1",
            kind: "fresh_recovery",
            previous_job_id: project.id,
            previous_revision: revision,
            new_job_id: new.id,
            new_revision: 1,
            source_sha256: source_sha256.to_owned(),
            previous_process_state: "unproven",
            execution_started: false,
        })
    }
}
