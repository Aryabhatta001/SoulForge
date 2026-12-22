//! Read-only recovery observations. Never clears locks or adopts output.
use super::{JobStore, directory, exists};
use crate::project::{ArtifactKind, EventData, JobAction, JobState, Project};
use serde::Serialize;
use std::io;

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
