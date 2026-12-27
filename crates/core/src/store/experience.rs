//! Project-local, metadata-only experience proposal ledger. Never promotes or retrieves lessons for execution.
use super::{JobStore, directory, exists, is_reparse, read_file, timestamp_ms, write_new};
use crate::project::{EventData, JobAction, JobEvent, Project, invalid, is_digest, sha256};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    fs, io,
    path::{Path, PathBuf},
};

const MAX_BYTES: usize = 4096;
const MAX_LESSONS: usize = 16;
const MAX_RETENTION_MS: u64 = 90 * 24 * 60 * 60 * 1000;

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum LessonKind {
    PreserveVerifiedOutput,
    ReviewBeforeRetry,
    PreserveInputAndLock,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Proposal {
    version: String,
    job_id: String,
    revision: u64,
    source_sha256: String,
    rust_sha256: String,
    verified_stdout_sha256: String,
    verification_revision: u64,
    evidence_sha256: String,
    event_id: String,
    lesson_id: String,
    strategy_version: String,
    kind: LessonKind,
    expires_at_ms: u64,
}
fn identifier(s: &str) -> bool {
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
        if bytes.len() > MAX_BYTES {
            return Err(invalid("lesson proposal exceeds 4 KiB"));
        }
        let p: Self = serde_json::from_slice(bytes).map_err(invalid)?;
        if p.version != "1"
            || !identifier(&p.event_id)
            || !identifier(&p.lesson_id)
            || p.event_id == p.lesson_id
            || !strategy(&p.strategy_version)
            || !is_digest(&p.source_sha256)
            || !is_digest(&p.rust_sha256)
            || !is_digest(&p.verified_stdout_sha256)
            || !is_digest(&p.evidence_sha256)
            || p.verification_revision == 0
            || p.verification_revision > p.revision
            || p.expires_at_ms == 0
        {
            return Err(invalid("invalid lesson metadata, identity or revision"));
        }
        crate::contracts::JobManifest::new(&p.job_id).map_err(invalid)?;
        Ok(p)
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct LessonObservation {
    pub lesson_id: String,
    pub event_id: String,
    pub proposal_sha256: String,
    pub job_revision: u64,
    pub verification_revision: u64,
    pub strategy_version: String,
    pub kind: &'static str,
    pub expires_at_ms: u64,
    pub status: &'static str,
}
impl LessonKind {
    fn label(self) -> &'static str {
        match self {
            Self::PreserveVerifiedOutput => "preserve_verified_output",
            Self::ReviewBeforeRetry => "review_before_retry",
            Self::PreserveInputAndLock => "preserve_input_and_lock",
        }
    }
}
#[derive(Debug, Serialize)]
pub struct ExperienceReport {
    pub version: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub proposals: Vec<LessonObservation>,
    pub authority: &'static str,
    pub qualification: &'static str,
}

struct Stored {
    proposal: Proposal,
    digest: String,
    revoked: bool,
}
fn publish(root: &Path, name: &str, bytes: &[u8]) -> io::Result<()> {
    if fs::read_dir(root)?.take(MAX_LESSONS * 2).count() >= MAX_LESSONS * 2 {
        return Err(invalid(
            "experience retention limit reached; manual review required",
        ));
    }
    let final_path = root.join(name);
    let temporary = root.join(format!(
        ".pending-{}-{}",
        std::process::id(),
        timestamp_ms()?
    ));
    write_new(&temporary, bytes)?;
    let result = fs::hard_link(&temporary, &final_path);
    let _ = fs::remove_file(temporary);
    result
}
fn revoke_bytes(id: &str, digest: &str) -> Vec<u8> {
    format!("{{\"version\":\"1\",\"lesson_id\":\"{id}\",\"proposal_sha256\":\"{digest}\",\"decision\":\"revoked\"}}\n").into_bytes()
}

impl JobStore {
    fn experience_root(&self, create: bool) -> io::Result<PathBuf> {
        let root = self.project.join(".soulforge/experience");
        if !exists(&root)? && create {
            fs::create_dir(&root)?;
        }
        if exists(&root)? {
            directory(&root)?;
        }
        Ok(root)
    }
    fn experience_records(&self, root: &Path) -> io::Result<Vec<Stored>> {
        if !exists(root)? {
            return Ok(Vec::new());
        }
        directory(root)?;
        let mut records = Vec::new();
        let mut revocations = Vec::new();
        let mut entries = 0;
        let mut ids = HashSet::new();
        let mut events = HashSet::new();
        for entry in fs::read_dir(root)? {
            let entry = entry?;
            entries += 1;
            if entries > MAX_LESSONS * 2 + 1 {
                return Err(invalid("experience retention limit exceeded"));
            }
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| invalid("invalid experience filename"))?;
            let metadata = fs::symlink_metadata(entry.path())?;
            if !metadata.is_file() || is_reparse(&metadata) {
                return Err(invalid("invalid experience file"));
            }
            if name.starts_with(".pending-") {
                continue;
            }
            let stem = name
                .strip_suffix(".json")
                .ok_or_else(|| invalid("unexpected experience filename"))?;
            let (revoked, rest) = if let Some(x) = stem.strip_prefix("lesson-") {
                (false, x)
            } else if let Some(x) = stem.strip_prefix("revoked-") {
                (true, x)
            } else {
                return Err(invalid("unexpected experience record"));
            };
            let (id, digest) = rest
                .split_once('-')
                .ok_or_else(|| invalid("experience identity missing"))?;
            if !identifier(id) || !is_digest(digest) {
                return Err(invalid("invalid experience identity"));
            }
            let bytes = read_file(&entry.path(), MAX_BYTES)?;
            if revoked {
                if bytes != revoke_bytes(id, digest) {
                    return Err(invalid("revocation bytes differ"));
                }
                revocations.push((id.to_string(), digest.to_string()));
            } else {
                let proposal = Proposal::parse(&bytes)?;
                if proposal.job_id != self.id
                    || proposal.lesson_id != id
                    || sha256(&bytes) != digest
                    || !ids.insert(id.to_string())
                    || !events.insert(proposal.event_id.clone())
                    || records.len() >= MAX_LESSONS
                {
                    return Err(invalid(
                        "experience identity, duplicate, or retention mismatch",
                    ));
                }
                records.push(Stored {
                    proposal,
                    digest: digest.into(),
                    revoked: false,
                });
            }
        }
        for (id, digest) in revocations {
            let row = records
                .iter_mut()
                .find(|r| r.proposal.lesson_id == id && r.digest == digest)
                .ok_or_else(|| invalid("revocation has no matching proposal"))?;
            if row.revoked {
                return Err(invalid("duplicate revocation"));
            }
            row.revoked = true;
        }
        records.sort_by(|a, b| a.proposal.lesson_id.cmp(&b.proposal.lesson_id));
        Ok(records)
    }
    fn proposal_matches(&self, p: &Proposal, project: &Project) -> io::Result<bool> {
        let Some(v) = project.verification.as_ref() else {
            return Ok(false);
        };
        if p.job_id != project.id
            || p.revision != project.revision
            || project.active_action.is_some()
            || p.source_sha256 != v.source_sha256
            || p.rust_sha256 != v.rust_sha256
            || p.verified_stdout_sha256 != v.stdout_sha256
        {
            return Ok(false);
        }
        let events = self.records()?;
        let Some(entry) = events.get((p.verification_revision - 1) as usize) else {
            return Ok(false);
        };
        if !matches!(&entry.event,EventData::Succeeded{action:JobAction::Verify,verification:Some(report),..} if report==v)
        {
            return Ok(false);
        }
        let bytes = read_file(
            &self
                .journal
                .join(format!("{:08}.json", p.verification_revision)),
            32_000_000,
        )?;
        let same: JobEvent = serde_json::from_slice(&bytes).map_err(invalid)?;
        Ok(same == *entry && sha256(&bytes) == p.evidence_sha256)
    }
    fn observations(&self, root: &Path, project: &Project) -> io::Result<ExperienceReport> {
        let now = timestamp_ms()?;
        let mut proposals = Vec::new();
        for record in self.experience_records(root)? {
            let p = record.proposal;
            let status = if record.revoked {
                "revoked"
            } else if p.expires_at_ms <= now {
                "expired"
            } else if !self.proposal_matches(&p, project)? {
                "stale"
            } else {
                "proposed"
            };
            proposals.push(LessonObservation {
                lesson_id: p.lesson_id,
                event_id: p.event_id,
                proposal_sha256: record.digest,
                job_revision: p.revision,
                verification_revision: p.verification_revision,
                strategy_version: p.strategy_version,
                kind: p.kind.label(),
                expires_at_ms: p.expires_at_ms,
                status,
            });
        }
        Ok(ExperienceReport {
            version: "1",
            job_id: project.id.clone(),
            revision: project.revision,
            proposals,
            authority: "none",
            qualification: "Project-local metadata proposals only. Expired, stale and revoked records are retained for review but not reusable. No lesson approval, retrieval for execution, experiment promotion or automatic action.",
        })
    }
    /// Explicit approval means local metadata retention, never lesson promotion.
    pub fn record_lesson(
        &self,
        path: &Path,
        approved: bool,
        revision: u64,
        digest: &str,
    ) -> io::Result<ExperienceReport> {
        if !approved || !is_digest(digest) {
            return Err(invalid(
                "explicit proposal storage approval and digest required",
            ));
        }
        let _writer = self.writer()?;
        let project = self.project()?;
        let bytes = read_file(path, MAX_BYTES)?;
        let p = Proposal::parse(&bytes)?;
        if project.revision != revision
            || sha256(&bytes) != digest
            || !self.proposal_matches(&p, &project)?
        {
            return Err(invalid(
                "lesson proposal does not match current committed verification",
            ));
        }
        let now = timestamp_ms()?;
        if p.expires_at_ms <= now || p.expires_at_ms > now.saturating_add(MAX_RETENTION_MS) {
            return Err(invalid("retention must be future and at most 90 days"));
        }
        if self.project()? != project || read_file(path, MAX_BYTES)? != bytes {
            return Err(invalid("job or proposal changed during inspection"));
        }
        let root = self.experience_root(true)?;
        let records = self.experience_records(&root)?;
        if let Some(row) = records
            .iter()
            .find(|r| r.proposal.lesson_id == p.lesson_id || r.proposal.event_id == p.event_id)
        {
            if row.digest == digest && !row.revoked {
                return self.observations(&root, &project);
            }
            return Err(invalid(
                "lesson/event already recorded with different or revoked proposal",
            ));
        }
        if records.len() >= MAX_LESSONS {
            return Err(invalid(
                "experience retention limit reached; human review required",
            ));
        }
        publish(
            &root,
            &format!("lesson-{}-{digest}.json", p.lesson_id),
            &bytes,
        )?;
        self.observations(&root, &project)
    }
    pub fn list_lessons(&self) -> io::Result<ExperienceReport> {
        let project = self.project()?;
        let root = self.experience_root(false)?;
        let report = self.observations(&root, &project)?;
        if self.project()? != project {
            return Err(invalid("job changed during experience inspection"));
        }
        Ok(report)
    }
    /// Append an explicit metadata revocation; never deletes the evidence.
    pub fn revoke_lesson(
        &self,
        id: &str,
        approved: bool,
        digest: &str,
    ) -> io::Result<ExperienceReport> {
        if !approved || !identifier(id) || !is_digest(digest) {
            return Err(invalid("explicit matching revocation approval required"));
        }
        let _writer = self.writer()?;
        let project = self.project()?;
        let root = self.experience_root(false)?;
        let records = self.experience_records(&root)?;
        let row = records
            .iter()
            .find(|r| r.proposal.lesson_id == id && r.digest == digest)
            .ok_or_else(|| invalid("matching proposal missing"))?;
        if !row.revoked {
            publish(
                &root,
                &format!("revoked-{id}-{digest}.json"),
                &revoke_bytes(id, digest),
            )?;
        }
        self.observations(&root, &project)
    }
}

/// An evidence-bound human review packet. Local receipt acknowledgment is separate
/// from the v1 lesson proposal lifecycle and never enables strategy reuse.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LessonReviewPlan {
    pub version: &'static str,
    pub kind: &'static str,
    pub authority: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub lesson_id: String,
    pub proposal_sha256: String,
    pub verification_revision: u64,
    pub evidence_sha256: String,
    pub review_sha256: String,
    pub acknowledged: bool,
    pub qualification: &'static str,
}

#[derive(Serialize)]
struct ReviewReceipt<'a> {
    version: &'static str,
    kind: &'static str,
    scope_sha256: String,
    job_id: &'a str,
    revision: u64,
    lesson_id: &'a str,
    proposal_sha256: &'a str,
    verification_revision: u64,
    evidence_sha256: &'a str,
    authority: &'static str,
}

impl JobStore {
    fn lesson_review_bytes(&self, row: &Stored) -> io::Result<Vec<u8>> {
        // Canonical job location prevents a copied packet or receipt from
        // becoming an acknowledgement in another workspace with the same ID.
        let scope_sha256 = sha256(
            &serde_json::to_vec(&(
                "soulforge_local_lesson_review_v1",
                fs::canonicalize(&self.project)?,
                &self.id,
            ))
            .map_err(invalid)?,
        );
        serde_json::to_vec(&ReviewReceipt {
            version: "1",
            kind: "lesson_review_acknowledgement",
            scope_sha256,
            job_id: &row.proposal.job_id,
            revision: row.proposal.revision,
            lesson_id: &row.proposal.lesson_id,
            proposal_sha256: &row.digest,
            verification_revision: row.proposal.verification_revision,
            evidence_sha256: &row.proposal.evidence_sha256,
            authority: "none",
        })
        .map_err(invalid)
    }

    fn lesson_review_root(&self) -> PathBuf {
        self.project.join(".soulforge/experience-reviews")
    }

    fn review_receipts(&self, records: &[Stored]) -> io::Result<HashSet<String>> {
        let root = self.lesson_review_root();
        let mut receipts = HashSet::new();
        if !exists(&root)? {
            return Ok(receipts);
        }
        directory(&root)?;
        for (index, entry) in fs::read_dir(&root)?.enumerate() {
            if index >= MAX_LESSONS {
                return Err(invalid("experience review retention limit exceeded"));
            }
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| invalid("invalid experience review filename"))?;
            let id = name
                .strip_prefix("review-")
                .and_then(|n| n.strip_suffix(".json"))
                .filter(|id| identifier(id))
                .ok_or_else(|| {
                    invalid("unexpected experience review record; manual review required")
                })?;
            let row = records
                .iter()
                .find(|row| row.proposal.lesson_id == id)
                .ok_or_else(|| invalid("experience review has no matching proposal"))?;
            if read_file(&entry.path(), MAX_BYTES)? != self.lesson_review_bytes(row)?
                || !receipts.insert(id.to_owned())
            {
                return Err(invalid("experience review identity or bytes differ"));
            }
        }
        Ok(receipts)
    }

    fn lesson_review_snapshot(
        &self,
        id: &str,
        project: &Project,
    ) -> io::Result<(LessonReviewPlan, Vec<u8>)> {
        if !identifier(id) {
            return Err(invalid("invalid lesson review identity"));
        }
        let records = self.experience_records(&self.experience_root(false)?)?;
        let row = records
            .iter()
            .find(|row| row.proposal.lesson_id == id)
            .ok_or_else(|| invalid("lesson review proposal missing"))?;
        if row.revoked
            || row.proposal.expires_at_ms <= timestamp_ms()?
            || !self.proposal_matches(&row.proposal, project)?
        {
            return Err(invalid(
                "lesson review proposal is revoked, expired or stale",
            ));
        }
        let receipts = self.review_receipts(&records)?;
        let bytes = self.lesson_review_bytes(row)?;
        let plan = LessonReviewPlan {
            version: "1",
            kind: "lesson_review_plan",
            authority: "none",
            job_id: project.id.clone(),
            revision: project.revision,
            lesson_id: id.to_owned(),
            proposal_sha256: row.digest.clone(),
            verification_revision: row.proposal.verification_revision,
            evidence_sha256: row.proposal.evidence_sha256.clone(),
            review_sha256: sha256(&bytes),
            acknowledged: receipts.contains(id),
            qualification: "Local metadata acknowledgement only. No lesson reuse, strategy activation, independent reviewer identity, causal performance claim or cross-project permission.",
        };
        Ok((plan, bytes))
    }

    /// Review immutable, current evidence; the plan itself has no authority.
    pub fn lesson_review_plan(&self, id: &str) -> io::Result<LessonReviewPlan> {
        let lock = self.project.join(".soulforge/lock");
        if exists(&lock)? {
            return Err(invalid("job has an observed writer lock"));
        }
        let project = self.project()?;
        let (plan, _) = self.lesson_review_snapshot(id, &project)?;
        if self.lesson_review_snapshot(id, &project)?.0 != plan
            || self.project()? != project
            || exists(&lock)?
        {
            return Err(invalid("job or lesson changed during review inspection"));
        }
        Ok(plan)
    }

    /// Append an explicitly reviewed metadata acknowledgement, never promote a lesson.
    pub fn record_lesson_review(
        &self,
        id: &str,
        approved: bool,
        review_sha256: &str,
    ) -> io::Result<LessonReviewPlan> {
        if !approved || !is_digest(review_sha256) {
            return Err(invalid(
                "explicit lesson review acknowledgement and digest required",
            ));
        }
        let _writer = self.writer()?;
        let project = self.project()?;
        let (plan, bytes) = self.lesson_review_snapshot(id, &project)?;
        if plan.review_sha256 != review_sha256 {
            return Err(invalid(
                "lesson review digest does not match current evidence",
            ));
        }
        if self.project()? != project || self.lesson_review_snapshot(id, &project)?.0 != plan {
            return Err(invalid(
                "job or lesson changed during review acknowledgement",
            ));
        }
        if !plan.acknowledged {
            let root = self.lesson_review_root();
            if !exists(&root)? {
                fs::create_dir(&root)?;
            }
            directory(&root)?;
            publish(&root, &format!("review-{id}.json"), &bytes)?;
        }
        let (recorded, _) = self.lesson_review_snapshot(id, &project)?;
        if !recorded.acknowledged || self.project()? != project {
            return Err(invalid("lesson acknowledgement could not be verified"));
        }
        Ok(recorded)
    }
}
