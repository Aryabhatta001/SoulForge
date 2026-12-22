//! Read-only attempt-budget evidence. Never starts or retries a worker.
use super::{JobStore, RecoveryPlan, exists};
use crate::project::{EventData, JobAction, Project, invalid};
use serde::Serialize;
use std::io;

#[derive(Debug, Serialize)]
pub struct AttemptPlan {
    pub version: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub source_sha256: String,
    pub action: JobAction,
    pub requested_max_attempts: u16,
    pub started: u16,
    pub succeeded: u16,
    pub failed: u16,
    pub unfinished: bool,
    pub remaining: u16,
    pub exhausted: bool,
    pub state_allows_action: bool,
    pub blockers: Vec<&'static str>,
    pub authority: &'static str,
    pub qualification: &'static str,
}

impl JobStore {
    /// Count committed attempts across a job's lifetime, including an
    /// unfinished start. A budget supplied for inspection is not persisted,
    /// negotiated, enforced, or authority to start another action.
    pub fn attempt_plan(&self, action: JobAction, max_attempts: u16) -> io::Result<AttemptPlan> {
        if !(1..=32).contains(&max_attempts) {
            return Err(invalid(
                "inspection budget must be between 1 and 32 attempts",
            ));
        }
        let lock = self.project.join(".soulforge/lock");
        let lock_at_start = exists(&lock)?;
        let events = self.records()?;
        let project = Project::replay(&self.id, &events)?;
        self.check_integrity(&project)?;
        let recovery: RecoveryPlan = self.recovery_plan()?;
        if recovery.revision != project.revision
            || recovery.job_id != project.id
            || recovery.state != project.state
            || recovery.unfinished_action != project.active_action
        {
            return Err(invalid("job changed during attempt inspection"));
        }
        let (mut started, mut succeeded, mut failed) = (0_u16, 0_u16, 0_u16);
        for entry in &events {
            match &entry.event {
                EventData::Started { action: recorded } if *recorded == action => started += 1,
                EventData::Succeeded {
                    action: recorded, ..
                } if *recorded == action => succeeded += 1,
                EventData::Failed {
                    action: recorded, ..
                } if *recorded == action => failed += 1,
                _ => {}
            }
        }
        let remaining = max_attempts.saturating_sub(started);
        let state_allows_action = project.state.after(action).is_ok();
        if self.records()? != events || self.project()? != project {
            return Err(invalid("job changed during attempt inspection"));
        }
        let mut blockers = Vec::new();
        if lock_at_start || recovery.lock_observed || exists(&lock)? {
            blockers.push("writer_lock_observed");
        }
        if project.active_action.is_some() {
            blockers.push("unfinished_action");
        }
        if !recovery.uncommitted_outputs.is_empty() {
            blockers.push("uncommitted_outputs");
        }
        if remaining == 0 {
            blockers.push("requested_budget_exhausted");
        }
        if !state_allows_action {
            blockers.push("state_does_not_allow_action");
        }
        blockers.push("worker_protocol_and_human_review_required");
        Ok(AttemptPlan {
            version: "1",
            job_id: project.id,
            revision: project.revision,
            source_sha256: project.source.sha256,
            action,
            requested_max_attempts: max_attempts,
            started,
            succeeded,
            failed,
            unfinished: project.active_action == Some(action),
            remaining,
            exhausted: remaining == 0,
            state_allows_action,
            blockers,
            authority: "none",
            qualification: "Read-only count of committed journal starts for the requested action over this job's lifetime. Legacy adopted history may be incomplete. The supplied inspection budget is not persisted or enforced. Observations are not an atomic snapshot, proof of process termination, clearance of artifacts, or authorization to retry, unlock, approve, or transition.",
        })
    }
}
