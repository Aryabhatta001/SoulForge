//! Read-only proposal binding. A planning report is not an approval.
use super::{JobStore, exists, read_file};
use crate::{
    contracts::{AppSpec, MAX_APP_SPEC_BYTES, ProposedModule},
    project::{JobState, invalid, sha256},
};
use serde::Serialize;
use std::{io, path::Path};

#[derive(Debug, Serialize)]
pub struct SpecPlan {
    pub version: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub source_sha256: String,
    pub spec_sha256: String,
    pub target: String,
    pub modules: Vec<ProposedModule>,
    pub behavior_count: usize,
    pub test_count: usize,
    pub unresolved_count: usize,
    pub authority: &'static str,
    pub qualification: &'static str,
}

impl JobStore {
    pub fn spec_plan(&self, path: &Path) -> io::Result<SpecPlan> {
        let lock = self.project.join(".soulforge/lock");
        if exists(&lock)? {
            return Err(invalid("job has an observed writer lock"));
        }
        let project = self.project()?;
        if project.state != JobState::Analyzed
            || project.active_action.is_some()
            || project.ir.is_none()
        {
            return Err(invalid(
                "spec proposal requires an analyzed job with committed inventory and no unfinished action",
            ));
        }
        let bytes = read_file(path, MAX_APP_SPEC_BYTES)?;
        let spec = AppSpec::from_json(&bytes).map_err(invalid)?;
        if spec.job_id != project.id
            || spec.source_sha256 != project.source.sha256
            || spec.behaviors.iter().any(|b| {
                b.evidence_lines
                    .iter()
                    .any(|line| *line > project.source.lines)
            })
        {
            return Err(invalid(
                "spec identity or evidence lines differ from committed source",
            ));
        }
        if self.project()? != project
            || exists(&lock)?
            || read_file(path, MAX_APP_SPEC_BYTES)? != bytes
        {
            return Err(invalid("job or spec changed during planning"));
        }
        Ok(SpecPlan {
            version: "1",
            job_id: project.id,
            revision: project.revision,
            source_sha256: project.source.sha256,
            spec_sha256: sha256(&bytes),
            target: spec.target,
            modules: spec.modules,
            behavior_count: spec.behaviors.len(),
            test_count: spec.behaviors.iter().map(|b| b.tests.len()).sum(),
            unresolved_count: spec.unknowns.len(),
            authority: "none",
            qualification: "Draft module labels and counts for human review. Source references are not proof; no approval, dependency selection, patch, executable, generated file or state change is authorized. Inspection is not atomic.",
        })
    }
}
