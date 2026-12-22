//! A read-only proposed worker/Studio handoff. Reports are not runtime authority.
use clap::ValueEnum;
use serde_json::{Value, json};
use soulforge_core::{
    contracts::{WorkerOutcome, WorkerOutcomeResult},
    project::JobAction,
    store::JobStore,
};
use std::path::Path;

#[derive(Clone, Copy, ValueEnum)]
pub(crate) enum ExpectedAction {
    Analyze,
    Draft,
    Verify,
    Export,
}

impl From<ExpectedAction> for JobAction {
    fn from(action: ExpectedAction) -> Self {
        match action {
            ExpectedAction::Analyze => Self::Analyze,
            ExpectedAction::Draft => Self::Draft,
            ExpectedAction::Verify => Self::Verify,
            ExpectedAction::Export => Self::Export,
        }
    }
}

pub(crate) fn inspect(
    store: &JobStore,
    job_id: &str,
    path: &Path,
    revision: u64,
    run_id: &str,
    action: JobAction,
    request_id: Option<&str>,
) -> Result<Value, String> {
    let project = store.project().map_err(|e| e.to_string())?;
    if project.revision != revision || project.active_action != Some(action) {
        return Err("expected revision and unfinished action do not match the job".into());
    }
    let outcome = WorkerOutcome::read(path).map_err(|e| e.to_string())?;
    outcome
        .ensure_identity(job_id, run_id, action)
        .map_err(|e| e.to_string())?;
    match (outcome.outcome(), request_id) {
        (WorkerOutcomeResult::Cancelled { .. }, Some(request)) => {
            outcome
                .ensure_cancellation_request(request)
                .map_err(|e| e.to_string())?;
        }
        (WorkerOutcomeResult::Cancelled { .. }, None) => {
            return Err("cancelled report requires independently issued request ID".into());
        }
        (_, Some(_)) => {
            return Err("expected cancellation request requires a cancelled report".into());
        }
        (_, None) => {}
    }
    if store.project().map_err(|e| e.to_string())? != project {
        return Err("job changed during outcome inspection".into());
    }
    Ok(json!({
        "version": "1",
        "kind": "worker_outcome_inspection",
        "job_id": job_id,
        "revision": revision,
        "state": project.state,
        "unfinished_action": action,
        "source_sha256": project.source.sha256,
        "reported_outcome": outcome,
        "authority": "none",
        "qualification": "Report matched supplied expected identities only; worker/channel identity, process termination and artifact commit are not established. No approval, retry, unlock or job transition."
    }))
}
