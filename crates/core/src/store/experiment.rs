//! Project-local experiment proposal registry. No strategy activation or autonomous rollback.
use super::{JobStore, directory, exists, is_reparse, read_file, timestamp_ms, write_new};
use crate::project::{Project, invalid, is_digest, sha256};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};
const MAX_BYTES: usize = 4096;
const MAX_PROPOSALS: usize = 8;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Metric {
    PeakPrivateBytes,
    PeakWorkingSetBytes,
    CpuMs,
    StartupMs,
    FootprintBytes,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    version: String,
    job_id: String,
    revision: u64,
    experiment_id: String,
    lesson_id: String,
    lesson_sha256: String,
    current_strategy: String,
    candidate_strategy: String,
    rollback_target: String,
    held_out_fixture_sha256: Vec<String>,
    metric: Metric,
    minimum_improvement_bps: u16,
    max_regression_bps: u16,
}
fn id(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn strategy(s: &str) -> bool {
    (1..=48).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}
impl Proposal {
    fn parse(bytes: &[u8]) -> io::Result<Self> {
        let p: Self = serde_json::from_slice(bytes).map_err(invalid)?;
        let unique: HashSet<_> = p.held_out_fixture_sha256.iter().collect();
        if p.version != "1"
            || !id(&p.experiment_id)
            || !id(&p.lesson_id)
            || !is_digest(&p.lesson_sha256)
            || !strategy(&p.current_strategy)
            || !strategy(&p.candidate_strategy)
            || p.current_strategy == p.candidate_strategy
            || p.rollback_target != p.current_strategy
            || !(2..=16).contains(&p.held_out_fixture_sha256.len())
            || unique.len() != p.held_out_fixture_sha256.len()
            || p.held_out_fixture_sha256.iter().any(|h| !is_digest(h))
            || !(1..=10_000).contains(&p.minimum_improvement_bps)
            || p.max_regression_bps > 10_000
        {
            return Err(invalid(
                "invalid experiment identity, held-out scope, strategy or thresholds",
            ));
        }
        crate::contracts::JobManifest::new(&p.job_id).map_err(invalid)?;
        Ok(p)
    }
}
#[derive(Serialize)]
struct Observation {
    experiment_id: String,
    proposal_sha256: String,
    lesson_id: String,
    lesson_sha256: String,
    revision: u64,
    current_strategy: String,
    candidate_strategy: String,
    rollback_target: String,
    held_out_fixture_sha256: Vec<String>,
    metric: Metric,
    minimum_improvement_bps: u16,
    max_regression_bps: u16,
    status: &'static str,
}
#[derive(Serialize)]
pub struct ExperimentReport {
    version: &'static str,
    job_id: String,
    revision: u64,
    experiments: Vec<Observation>,
    authority: &'static str,
    qualification: &'static str,
}
struct Stored {
    proposal: Proposal,
    digest: String,
    withdrawn: bool,
}
fn withdrawal(id: &str, digest: &str) -> Vec<u8> {
    format!("{{\"version\":\"1\",\"experiment_id\":\"{id}\",\"proposal_sha256\":\"{digest}\",\"decision\":\"withdrawn\"}}\n").into_bytes()
}
fn publish(root: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    if fs::read_dir(root)?.take(MAX_PROPOSALS * 2).count() >= MAX_PROPOSALS * 2 {
        return Err(invalid("experiment retention limit reached"));
    }
    let tmp = root.join(format!(
        ".pending-{}-{}",
        std::process::id(),
        timestamp_ms()?
    ));
    write_new(&tmp, bytes)?;
    let result = fs::hard_link(&tmp, root.join(name));
    let _ = fs::remove_file(tmp);
    result
}
impl JobStore {
    fn experiment_root(&self, create: bool) -> io::Result<PathBuf> {
        let root = self.project.join(".soulforge/experiments");
        if !exists(&root)? && create {
            fs::create_dir(&root)?;
        }
        if exists(&root)? {
            directory(&root)?;
        }
        Ok(root)
    }
    fn experiment_records(&self, root: &Path) -> io::Result<Vec<Stored>> {
        if !exists(root)? {
            return Ok(Vec::new());
        }
        directory(root)?;
        let mut stored = Vec::new();
        let mut withdrawn = Vec::new();
        let mut ids = HashSet::new();
        for (idx, e) in fs::read_dir(root)?.enumerate() {
            if idx > MAX_PROPOSALS * 2 {
                return Err(invalid("experiment retention limit exceeded"));
            }
            let e = e?;
            let name = e
                .file_name()
                .into_string()
                .map_err(|_| invalid("invalid experiment filename"))?;
            let metadata = fs::symlink_metadata(e.path())?;
            if !metadata.is_file() || is_reparse(&metadata) {
                return Err(invalid("invalid experiment file"));
            }
            if name.starts_with(".pending-") {
                continue;
            }
            let stem = name
                .strip_suffix(".json")
                .ok_or_else(|| invalid("invalid experiment name"))?;
            let (is_withdrawal, rest) = if let Some(s) = stem.strip_prefix("experiment-") {
                (false, s)
            } else if let Some(s) = stem.strip_prefix("withdrawn-") {
                (true, s)
            } else {
                return Err(invalid("unknown experiment entry"));
            };
            let (id_value, digest) = rest
                .split_once('-')
                .ok_or_else(|| invalid("experiment digest missing"))?;
            if !id(id_value) || !is_digest(digest) {
                return Err(invalid("invalid experiment filename identity"));
            }
            let bytes = read_file(&e.path(), MAX_BYTES)?;
            if is_withdrawal {
                if bytes != withdrawal(id_value, digest) {
                    return Err(invalid("withdrawal bytes differ"));
                }
                withdrawn.push((id_value.to_string(), digest.to_string()));
            } else {
                let p = Proposal::parse(&bytes)?;
                if p.job_id != self.id
                    || p.experiment_id != id_value
                    || sha256(&bytes) != digest
                    || !ids.insert(id_value.to_string())
                    || stored.len() >= MAX_PROPOSALS
                {
                    return Err(invalid(
                        "experiment identity, digest, duplicate or retention mismatch",
                    ));
                }
                stored.push(Stored {
                    proposal: p,
                    digest: digest.into(),
                    withdrawn: false,
                });
            }
        }
        for (id_value, digest) in withdrawn {
            let row = stored
                .iter_mut()
                .find(|r| r.proposal.experiment_id == id_value && r.digest == digest)
                .ok_or_else(|| invalid("withdrawal missing proposal"))?;
            if row.withdrawn {
                return Err(invalid("duplicate withdrawal"));
            }
            row.withdrawn = true;
        }
        stored.sort_by(|a, b| a.proposal.experiment_id.cmp(&b.proposal.experiment_id));
        Ok(stored)
    }
    fn experiment_matches(&self, p: &Proposal, project: &Project) -> io::Result<bool> {
        if project.active_action.is_some()
            || p.job_id != project.id
            || p.revision != project.revision
            || project.verification.is_none()
            || p.held_out_fixture_sha256.contains(&project.source.sha256)
        {
            return Ok(false);
        }
        let lessons = self.list_lessons()?;
        Ok(lessons.revision == project.revision
            && lessons.proposals.iter().any(|l| {
                l.lesson_id == p.lesson_id
                    && l.proposal_sha256 == p.lesson_sha256
                    && l.status == "proposed"
                    && l.strategy_version == p.current_strategy
            }))
    }
    fn experiments_for(&self, root: &Path, project: &Project) -> io::Result<ExperimentReport> {
        let mut experiments = Vec::new();
        for row in self.experiment_records(root)? {
            let p = row.proposal;
            let status = if row.withdrawn {
                "withdrawn"
            } else if !self.experiment_matches(&p, project)? {
                "stale"
            } else {
                "proposed"
            };
            experiments.push(Observation {
                experiment_id: p.experiment_id,
                proposal_sha256: row.digest,
                lesson_id: p.lesson_id,
                lesson_sha256: p.lesson_sha256,
                revision: p.revision,
                current_strategy: p.current_strategy,
                candidate_strategy: p.candidate_strategy,
                rollback_target: p.rollback_target,
                held_out_fixture_sha256: p.held_out_fixture_sha256,
                metric: p.metric,
                minimum_improvement_bps: p.minimum_improvement_bps,
                max_regression_bps: p.max_regression_bps,
                status,
            });
        }
        Ok(ExperimentReport {
            version: "1",
            job_id: project.id.clone(),
            revision: project.revision,
            experiments,
            authority: "none",
            qualification: "Experiment metadata only, not held-out provenance, approval, activation or rollback. Withdrawal never changes a strategy or frozen tests.",
        })
    }
    pub fn record_experiment(
        &self,
        path: &Path,
        approved: bool,
        revision: u64,
        digest: &str,
    ) -> io::Result<ExperimentReport> {
        if !approved || !is_digest(digest) {
            return Err(invalid(
                "explicit experiment record approval and digest required",
            ));
        }
        let _writer = self.writer()?;
        let project = self.project()?;
        let bytes = read_file(path, MAX_BYTES)?;
        let p = Proposal::parse(&bytes)?;
        if project.revision != revision
            || sha256(&bytes) != digest
            || !self.experiment_matches(&p, &project)?
        {
            return Err(invalid(
                "experiment proposal does not match current scoped lesson and review identity",
            ));
        }
        if self.project()? != project || read_file(path, MAX_BYTES)? != bytes {
            return Err(invalid("experiment proposal or job changed"));
        }
        let root = self.experiment_root(true)?;
        let previous = self.experiment_records(&root)?;
        if let Some(row) = previous
            .iter()
            .find(|r| r.proposal.experiment_id == p.experiment_id)
        {
            if row.digest == digest && !row.withdrawn {
                return self.experiments_for(&root, &project);
            }
            return Err(invalid("experiment identity already used or withdrawn"));
        }
        if previous.len() >= MAX_PROPOSALS {
            return Err(invalid("experiment retention limit reached"));
        }
        publish(
            &root,
            &format!("experiment-{}-{digest}.json", p.experiment_id),
            &bytes,
        )?;
        self.experiments_for(&root, &project)
    }
    pub fn list_experiments(&self) -> io::Result<ExperimentReport> {
        let project = self.project()?;
        let root = self.experiment_root(false)?;
        let report = self.experiments_for(&root, &project)?;
        if self.project()? != project {
            return Err(invalid("job changed during experiment inspection"));
        }
        Ok(report)
    }
    pub fn withdraw_experiment(
        &self,
        id_value: &str,
        approved: bool,
        digest: &str,
    ) -> io::Result<ExperimentReport> {
        if !approved || !id(id_value) || !is_digest(digest) {
            return Err(invalid("explicit exact experiment withdrawal required"));
        }
        let _writer = self.writer()?;
        let project = self.project()?;
        let root = self.experiment_root(false)?;
        let previous = self.experiment_records(&root)?;
        let row = previous
            .iter()
            .find(|r| r.proposal.experiment_id == id_value && r.digest == digest)
            .ok_or_else(|| invalid("matching experiment missing"))?;
        if !row.withdrawn {
            publish(
                &root,
                &format!("withdrawn-{id_value}-{digest}.json"),
                &withdrawal(id_value, digest),
            )?;
        }
        self.experiments_for(&root, &project)
    }
}
