//! Read-only human review data for a committed draft.
use super::{JobStore, exists};
use crate::{
    contracts::BehaviorContract,
    project::{
        ArtifactKind, ArtifactSnapshot, JobState, SourceSnapshot, VerificationReport, invalid,
        sha256,
    },
};
use serde::Serialize;
use std::io;

#[derive(Debug, Serialize)]
pub struct ReviewPlan {
    pub version: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub state: JobState,
    pub source: SourceSnapshot,
    pub artifacts: Vec<ArtifactSnapshot>,
    pub behavior: BehaviorContract,
    pub expected_stdout_sha256: String,
    pub prior_verification: Option<VerificationReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native_assembly: Option<super::NativeAssembly>,
    pub qualification: &'static str,
}
impl JobStore {
    /// Read the actual committed behavior contract, not a newly supplied draft.
    /// This inspection does not approve or authorize any later operation.
    pub fn review_plan(&self) -> io::Result<ReviewPlan> {
        let lock = self.project.join(".soulforge/lock");
        if exists(&lock)? {
            return Err(invalid("job has an observed writer lock"));
        }
        let project = self.project()?;
        if project.active_action.is_some() {
            return Err(invalid("job has an unfinished action"));
        }
        if !matches!(
            project.state,
            JobState::Drafted | JobState::Verified | JobState::Exported
        ) {
            return Err(invalid("job has no committed behavior draft"));
        }
        let bytes = self.artifact_bytes(ArtifactKind::Contract)?;
        let contract_hash = sha256(&bytes);
        let has_hash = |kind, hash: &str| {
            project
                .artifacts
                .iter()
                .any(|a| a.kind == kind && a.sha256 == hash)
        };
        let behavior = BehaviorContract::from_json(&bytes).map_err(invalid)?;
        if !has_hash(ArtifactKind::Contract, &contract_hash)
            || behavior.source_sha256() != project.source.sha256
            || !has_hash(ArtifactKind::Rust, behavior.rust_sha256())
            || behavior
                .evidence()
                .iter()
                .any(|entry| entry.line() > project.source.lines)
        {
            return Err(invalid(
                "draft evidence or hashes differ from the committed source and artifacts",
            ));
        }
        let expected_stdout_sha256 = sha256(behavior.expected_stdout().as_bytes());
        if project
            .verification
            .as_ref()
            .is_some_and(|r| r.stdout_sha256 != expected_stdout_sha256)
        {
            return Err(invalid(
                "prior verification stdout hash differs from expected behavior",
            ));
        }
        let native_assembly = self.native_review_evidence(&project)?;
        if self.project()? != project || exists(&lock)? {
            return Err(invalid("job changed during review inspection"));
        }
        Ok(ReviewPlan {
            version: "1",
            job_id: project.id,
            revision: project.revision,
            state: project.state,
            source: project.source,
            artifacts: project.artifacts,
            behavior,
            expected_stdout_sha256,
            prior_verification: project.verification,
            native_assembly,
            qualification: "Snapshot for human review only. Inspect the exact source and generated draft; evidence lines are references, not proof of behavior. No approval or permission to verify/export is recorded by this command.",
        })
    }
}
