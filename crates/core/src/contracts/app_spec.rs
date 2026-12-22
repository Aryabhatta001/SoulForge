//! Proposed single-source application specification for planning only.
use super::{
    ContractError, JobManifest, read_regular_file, worker_outcome::parse_exact_diagnostic_line,
};
use crate::project::is_digest;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use serde_json::value::RawValue;
use std::{collections::HashSet, path::Path};

pub const MAX_APP_SPEC_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposedBehavior {
    pub id: String,
    pub inputs: Vec<String>,
    pub outputs: Vec<String>,
    pub errors: Vec<String>,
    pub side_effects: Vec<String>,
    #[serde(deserialize_with = "lines")]
    pub evidence_lines: Vec<u32>,
    pub tests: Vec<String>,
}

fn lines<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u32>, D::Error> {
    Vec::<Box<RawValue>>::deserialize(d)?
        .into_iter()
        .map(|raw| {
            parse_exact_diagnostic_line(raw.get())
                .map(|n| n.get())
                .ok_or_else(|| D::Error::custom("evidence line must be a positive u32 integer"))
        })
        .collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposedModule {
    pub name: String,
    pub behavior_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AppSpec {
    pub version: String,
    pub job_id: String,
    pub source_sha256: String,
    pub source_language: String,
    pub target: String,
    pub behaviors: Vec<ProposedBehavior>,
    pub unknowns: Vec<String>,
    pub modules: Vec<ProposedModule>,
}

fn key(s: &str) -> bool {
    (1..=48).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}
fn descriptions(list: &[String]) -> bool {
    list.len() <= 32
        && list
            .iter()
            .all(|s| !s.trim().is_empty() && s.chars().count() <= 512)
}

impl AppSpec {
    pub fn from_json(bytes: &[u8]) -> Result<Self, ContractError> {
        if bytes.len() > MAX_APP_SPEC_BYTES {
            return Err(ContractError::Invalid("AppSpec exceeds 64 KiB"));
        }
        let spec: Self = serde_json::from_slice(bytes)?;
        spec.validate()?;
        Ok(spec)
    }
    pub fn read(path: &Path) -> Result<Self, ContractError> {
        Self::from_json(&read_regular_file(path, MAX_APP_SPEC_BYTES)?)
    }
    fn validate(&self) -> Result<(), ContractError> {
        JobManifest::new(&self.job_id)?;
        if self.version != "1"
            || self.source_language != "python"
            || self.target != "rust-cli"
            || !is_digest(&self.source_sha256)
        {
            return Err(ContractError::Invalid(
                "unsupported AppSpec version, source identity or target",
            ));
        }
        if !(1..=64).contains(&self.behaviors.len())
            || !(1..=32).contains(&self.modules.len())
            || !descriptions(&self.unknowns)
        {
            return Err(ContractError::Invalid(
                "invalid AppSpec collection size or unknown descriptions",
            ));
        }
        let mut behavior_ids = HashSet::new();
        let mut test_ids = HashSet::new();
        for b in &self.behaviors {
            let unique_lines: HashSet<_> = b.evidence_lines.iter().collect();
            if !key(&b.id)
                || !behavior_ids.insert(b.id.as_str())
                || !descriptions(&b.inputs)
                || !descriptions(&b.outputs)
                || !descriptions(&b.errors)
                || !descriptions(&b.side_effects)
                || !(1..=32).contains(&b.evidence_lines.len())
                || unique_lines.len() != b.evidence_lines.len()
                || !(1..=32).contains(&b.tests.len())
                || b.tests
                    .iter()
                    .any(|t| !key(t) || !test_ids.insert(t.as_str()))
            {
                return Err(ContractError::Invalid(
                    "invalid behavior, duplicate identity, evidence or tests",
                ));
            }
        }
        let mut modules = HashSet::new();
        let mut assigned = HashSet::new();
        for m in &self.modules {
            // Logical module labels only. No paths or Rust source are supplied.
            if !key(&m.name)
                || !modules.insert(m.name.as_str())
                || m.behavior_ids.is_empty()
                || m.behavior_ids.len() > 64
                || m.behavior_ids
                    .iter()
                    .any(|id| !behavior_ids.contains(id.as_str()) || !assigned.insert(id.as_str()))
            {
                return Err(ContractError::Invalid(
                    "invalid module, missing or duplicated behavior assignment",
                ));
            }
        }
        if !modules.contains("main") || assigned != behavior_ids {
            return Err(ContractError::Invalid(
                "module plan must include main and assign every behavior exactly once",
            ));
        }
        Ok(())
    }
}
