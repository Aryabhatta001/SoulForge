//! Read-only observations and explicitly reviewed fresh-source recovery. Never clears preexisting locks or adopts output.
use super::{JobStore, directory, exists, read_file, write_new};
use crate::project::{
    ArtifactKind, EventData, JobAction, JobEvent, JobState, Project, SourceSnapshot, invalid,
    is_digest, sha256,
};
use serde::{Deserialize, Serialize};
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
    fn uncommitted_outputs(&self, project: &Project) -> io::Result<Vec<UncommittedOutput>> {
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

        Ok(uncommitted_outputs)
    }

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

        let uncommitted_outputs = self.uncommitted_outputs(&project)?;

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
        let events = previous.records()?;
        let project = Project::replay(&previous.id, &events)?;
        previous.check_integrity(&project)?;
        if observed.revision != revision
            || project.revision != revision
            || project.source.sha256 != source_sha256
        {
            return Err(invalid(
                "reviewed revision or source digest differs from current job",
            ));
        }
        let reason = if project.active_action.is_some() {
            "unfinished_action"
        } else if matches!(
            events.last().map(|entry| &entry.event),
            Some(EventData::Failed { .. })
        ) {
            "recorded_failure"
        } else if !previous.uncommitted_outputs(&project)?.is_empty() {
            "residual_output_observed"
        } else {
            return Err(invalid(
                "recovery issue no longer observed under writer lock",
            ));
        };
        let previous_history_sha256 = history_digest(&events)?;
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
        let new = new.import_bytes_before_commit(&bytes, |destination, entry| {
            let record = FreshRecoveryLineage {
                version: "1".into(),
                kind: "fresh_recovery_lineage".into(),
                authority: "none".into(),
                previous_job_id: project.id.clone(),
                previous_revision: revision,
                previous_history_sha256,
                previous_reason: reason.into(),
                new_job_id: destination.id.clone(),
                new_revision: 1,
                new_import_event_sha256: event_digest(entry)?,
                source_sha256: source_sha256.into(),
                previous_process_state: "unproven".into(),
                execution_started: false,
            };
            let bytes = serde_json::to_vec_pretty(&record).map_err(invalid)?;
            if bytes.len() > MAX_LINEAGE_BYTES {
                return Err(invalid("recovery lineage exceeds byte limit"));
            }
            write_new(&destination.lineage_path(), &bytes)
        })?;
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

const MAX_LINEAGE_BYTES: usize = 4096;

fn event_digest(event: &JobEvent) -> io::Result<String> {
    Ok(sha256(&serde_json::to_vec(event).map_err(invalid)?))
}

// Stable logical v1 event encoding, not a hash of journal whitespace.
// Hash each bounded event separately, then hash the domain and ordered digests.
fn history_digest(events: &[JobEvent]) -> io::Result<String> {
    let mut encoded = b"SOULFORGE-FRESH-RECOVERY-HISTORY-v1\n".to_vec();
    for event in events {
        encoded.extend_from_slice(event_digest(event)?.as_bytes());
        encoded.push(b'\n');
    }
    Ok(sha256(&encoded))
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FreshRecoveryLineage {
    version: String,
    kind: String,
    authority: String,
    previous_job_id: String,
    previous_revision: u64,
    previous_history_sha256: String,
    previous_reason: String,
    new_job_id: String,
    new_revision: u64,
    new_import_event_sha256: String,
    source_sha256: String,
    previous_process_state: String,
    execution_started: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct FreshRecoveryStatus {
    pub version: &'static str,
    pub kind: &'static str,
    pub authority: &'static str,
    pub previous_job_id: String,
    pub previous_revision: u64,
    pub previous_current_revision: u64,
    pub previous_history_sha256: String,
    pub previous_reason: String,
    pub new_job_id: String,
    pub new_revision: u64,
    pub new_current_revision: u64,
    pub new_import_event_sha256: String,
    pub source_sha256: String,
    pub lineage_sha256: String,
    pub previous_process_state: &'static str,
    pub execution_started_by_recovery: bool,
}

impl JobStore {
    fn lineage_path(&self) -> std::path::PathBuf {
        self.project.join(".soulforge/fresh-recovery-v1.json")
    }

    /// Recheck lineage against both exact committed journal identities. No
    /// writes, execution, lock changes or proof of terminal process state.
    pub fn fresh_recovery_status(
        workspace: &Path,
        new_id: &str,
    ) -> io::Result<FreshRecoveryStatus> {
        let new = Self::open(workspace, new_id)?;
        let path = new.lineage_path();
        let raw = read_file(&path, MAX_LINEAGE_BYTES)?;
        let record: FreshRecoveryLineage = serde_json::from_slice(&raw).map_err(invalid)?;
        if record.version != "1"
            || record.kind != "fresh_recovery_lineage"
            || record.authority != "none"
            || record.new_job_id != new_id
            || record.previous_job_id == new_id
            || record.new_revision != 1
            || record.previous_revision == 0
            || record.previous_revision > super::MAX_EVENTS as u64
            || record.previous_process_state != "unproven"
            || record.execution_started
            || !is_digest(&record.previous_history_sha256)
            || !is_digest(&record.new_import_event_sha256)
            || !is_digest(&record.source_sha256)
        {
            return Err(invalid("invalid fresh recovery lineage"));
        }
        let new_events = new.records()?;
        let new_project = Project::replay(new_id, &new_events)?;
        new.check_integrity(&new_project)?;
        let first = new_events
            .first()
            .ok_or_else(|| invalid("missing import event"))?;
        if !matches!(&first.event, EventData::Imported { .. })
            || event_digest(first)? != record.new_import_event_sha256
            || new_project.source.sha256 != record.source_sha256
        {
            return Err(invalid("fresh recovery import identity changed"));
        }

        let old = Self::open(workspace, &record.previous_job_id)?;
        let old_events = old.records()?;
        let old_project = Project::replay(&old.id, &old_events)?;
        old.check_integrity(&old_project)?;
        let prefix = old_events
            .get(..record.previous_revision as usize)
            .ok_or_else(|| invalid("previous recovery history is missing"))?;
        let historical = Project::replay(&old.id, prefix)?;
        if history_digest(prefix)? != record.previous_history_sha256
            || historical.source != new_project.source
            || historical.source.sha256 != record.source_sha256
        {
            return Err(invalid("previous recovery history or source changed"));
        }
        // Residual output presence is a historical observation, not proof of
        // its content, current existence, or termination.
        let active = historical.active_action.is_some();
        let failed = matches!(
            prefix.last().map(|entry| &entry.event),
            Some(EventData::Failed { .. })
        );
        if !match record.previous_reason.as_str() {
            "unfinished_action" => active,
            "recorded_failure" => !active && failed,
            "residual_output_observed" => !active && !failed,
            _ => false,
        } {
            return Err(invalid("lineage reason differs from historical journal"));
        }
        if new.records()? != new_events
            || old.records()? != old_events
            || read_file(&path, MAX_LINEAGE_BYTES)? != raw
        {
            return Err(invalid("recovery lineage changed during inspection"));
        }

        Ok(FreshRecoveryStatus {
            version: "1",
            kind: "fresh_recovery_status",
            authority: "none",
            previous_job_id: record.previous_job_id,
            previous_revision: record.previous_revision,
            previous_current_revision: old_project.revision,
            previous_history_sha256: record.previous_history_sha256,
            previous_reason: record.previous_reason,
            new_job_id: record.new_job_id,
            new_revision: record.new_revision,
            new_current_revision: new_project.revision,
            new_import_event_sha256: record.new_import_event_sha256,
            source_sha256: record.source_sha256,
            lineage_sha256: sha256(&raw),
            previous_process_state: "unproven",
            execution_started_by_recovery: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_lineage_write_cannot_publish_import_event() {
        let folder = tempfile::tempdir().unwrap();
        let workspace = folder.path().join("workspace");
        crate::init_workspace(&workspace).unwrap();
        let store = JobStore::location(&workspace, "partial").unwrap();
        let error = store
            .import_bytes_before_commit(b"print('not executed')\n", |destination, entry| {
                assert_eq!(entry.sequence, 1);
                assert!(destination.records()?.is_empty());
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "synthetic receipt write failure",
                ))
            })
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        let partial = JobStore::open(&workspace, "partial").unwrap();
        assert!(partial.records().unwrap().is_empty());
        assert!(partial.project().is_err());
        assert!(JobStore::fresh_recovery_status(&workspace, "partial").is_err());
        assert!(
            JobStore::location(&workspace, "partial")
                .unwrap()
                .import_bytes(b"another source")
                .is_err()
        );
    }
}
