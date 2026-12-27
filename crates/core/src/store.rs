//! Append-only local job records. Requires a trusted workspace without hostile writers.
use crate::{
    contracts::{BehaviorContract, JobManifest},
    project::{
        ArtifactKind, ArtifactSnapshot, EventData, JobAction, JobEvent, JobState, Project,
        ProjectIr, SourceSnapshot, VerificationReport, invalid, sha256,
    },
};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

mod assembly;
pub use assembly::NativeAssembly;
mod attempt;
mod benchmark;
mod bundle;
mod bundle_assembly;
mod bundle_package;
pub use bundle::{BundleReceipt, bundle_graph, bundle_status, import_bundle};
pub use bundle_assembly::{
    BundleApproval, StringBundlePlan, StringBundleStatus, assemble_bundle_greeting,
    assemble_bundle_strings, bundle_candidate_status, bundle_string_plan, bundle_string_status,
};
pub use bundle_package::{bundle_package, bundle_package_plan, bundle_package_status};
mod experience;
mod experiment;
mod fixture_runner;
pub use experience::ExperienceReport;
pub use experiment::ExperimentReport;
pub use fixture_runner::{fixture_plan, fixture_status, verify_fixture};
mod native_evidence;
mod native_handoff;
mod native_handoff_benchmark;
mod native_package;
pub use native_package::NativeSourcePackagePlan;
mod inventory_v2;
pub use inventory_v2::InventoryV2Inspection;
mod recovery;
mod resource;
pub use resource::ResourceReport;
mod static_cancel;
pub use static_cancel::{StaticCancelPlan, StaticCancelTicket};
mod static_retry;
pub use static_retry::{RetryDisposition, STATIC_WORKER_MAX_STARTS, StaticRetryPlan};
mod review;
mod spec;
pub use attempt::AttemptPlan;
pub use benchmark::{BenchmarkReport, ImplementationTiming, TimingSummary};
pub use recovery::{
    FreshRecoveryReceipt, FreshRecoveryStatus, RecordedFailure, RecoveryPlan,
    RecoveryRecommendation, UncommittedOutput,
};
pub use review::ReviewPlan;
pub use spec::SpecPlan;

pub const MAX_EVENTS: usize = 512;
const MAX_RECORD_BYTES: usize = 32_000_000;
const MAX_JOURNAL_BYTES: usize = 64_000_000;
const MAX_ARTIFACT_BYTES: usize = 16_000_000;

fn directory(path: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() || is_reparse(&metadata) {
        return Err(invalid(format!(
            "expected local directory at {}",
            path.display()
        )));
    }
    Ok(())
}

fn is_reparse(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes() & 0x400 != 0
    }
    #[cfg(not(windows))]
    {
        metadata.file_type().is_symlink()
    }
}

/// Bounded exact-name check for fixed, native-owned file layouts. Read only;
/// reject unexpected entries and reparse points rather than recursing.
fn exact_directory_entries(path: &Path, names: &[&str]) -> io::Result<()> {
    directory(path)?;
    let mut count = 0;
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        count += 1;
        if count > names.len()
            || !names
                .iter()
                .any(|name| entry.file_name() == std::ffi::OsStr::new(name))
            || is_reparse(&fs::symlink_metadata(entry.path())?)
        {
            return Err(invalid("fixed native file set differs"));
        }
    }
    if count != names.len() {
        return Err(invalid("fixed native file set differs"));
    }
    Ok(())
}

fn read_file(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || is_reparse(&metadata) {
        return Err(invalid(format!(
            "expected regular file at {}",
            path.display()
        )));
    }
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(invalid(format!(
            "file exceeds {limit} bytes: {}",
            path.display()
        )));
    }
    Ok(bytes)
}

fn exists(path: &Path) -> io::Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn write_new(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn timestamp_ms() -> io::Result<u64> {
    u64::try_from(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(invalid)?
            .as_millis(),
    )
    .map_err(invalid)
}

/// Typed integrity failures for consumers; never infer a valid project from these.
#[derive(Debug)]
pub enum IntegrityViolation {
    SourceChanged,
    ArtifactChanged(ArtifactKind),
}

impl std::fmt::Display for IntegrityViolation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SourceChanged => f.write_str("imported source changed; use a fresh job ID"),
            Self::ArtifactChanged(kind) => write!(f, "recorded artifact changed: {}", kind.path()),
        }
    }
}

impl std::error::Error for IntegrityViolation {}

#[derive(Clone, Debug)]
pub struct JobStore {
    project: PathBuf,
    artifacts: PathBuf,
    journal: PathBuf,
    id: String,
}

impl JobStore {
    fn location(workspace: &Path, id: &str) -> io::Result<Self> {
        JobManifest::new(id).map_err(invalid)?;
        directory(workspace)?;
        directory(&workspace.join("projects"))?;
        directory(&workspace.join("artifacts"))?;
        let project = workspace.join("projects").join(format!("job-{id}"));
        Ok(Self {
            journal: project.join(".soulforge/events"),
            project,
            artifacts: workspace.join("artifacts").join(format!("job-{id}")),
            id: id.into(),
        })
    }

    /// Copy input bytes once. Like the original importer, a failed write may leave a partial job.
    pub fn import(workspace: &Path, id: &str, input: &Path) -> io::Result<Self> {
        let store = Self::location(workspace, id)?;
        let bytes = read_file(input, 1024 * 1024)?;
        store.import_bytes(&bytes)
    }

    fn import_bytes(self, bytes: &[u8]) -> io::Result<Self> {
        self.import_bytes_before_commit(bytes, |_, _| Ok(()))
    }

    fn import_bytes_before_commit(
        self,
        bytes: &[u8],
        before_commit: impl FnOnce(&Self, &JobEvent) -> io::Result<()>,
    ) -> io::Result<Self> {
        let store = self;
        let source = SourceSnapshot::from_bytes(bytes)?;
        fs::create_dir(&store.project)?;
        write_new(&store.project.join("source.py"), bytes)?;
        write_new(
            &store.project.join("job.json"),
            &serde_json::to_vec_pretty(&JobManifest::new(&store.id).map_err(invalid)?)
                .map_err(invalid)?,
        )?;
        store.create_journal()?;
        store.append_before_commit(EventData::Imported { source }, |entry| {
            before_commit(&store, entry)
        })?;
        Ok(store)
    }

    pub fn open(workspace: &Path, id: &str) -> io::Result<Self> {
        let store = Self::location(workspace, id)?;
        store.check_manifest()?;
        if !exists(&store.project.join(".soulforge"))? {
            return Err(invalid(
                "job is not tracked; run soulforge track ID with the same workspace",
            ));
        }
        directory(&store.project.join(".soulforge"))?;
        directory(&store.journal)?;
        Ok(store)
    }

    /// Adopt validated static artifacts from an older job. Never infer verification from a ZIP.
    pub fn adopt(workspace: &Path, id: &str) -> io::Result<Self> {
        let store = Self::location(workspace, id)?;
        store.check_manifest()?;
        let source =
            SourceSnapshot::from_bytes(&read_file(&store.project.join("source.py"), 1024 * 1024)?)?;
        let mut state = JobState::Imported;
        let mut artifacts = Vec::new();
        let mut ir = None;
        if exists(&store.artifacts)? {
            directory(&store.artifacts)?;
            if exists(&store.artifacts.join("analysis.json"))? {
                let bytes = store.artifact_bytes(ArtifactKind::Analysis)?;
                ir = Some(ProjectIr::from_analysis(id, &source, &bytes)?);
                artifacts.push(snapshot(ArtifactKind::Analysis, &bytes));
                state = JobState::Analyzed;
            }
            if exists(&store.artifacts.join("draft"))? {
                if ir.is_none() {
                    return Err(invalid("existing draft has no matching analysis"));
                }
                if assembly::is_native_cargo(&store.artifact_bytes(ArtifactKind::Cargo)?) {
                    return Err(invalid(
                        "native-marked draft cannot be adopted; use its original tracked job",
                    ));
                }
                artifacts.extend(store.draft_artifacts(&source)?);
                state = JobState::Drafted;
            }
        }
        store.create_journal()?;
        store.append(EventData::Adopted {
            source,
            state,
            artifacts,
            ir,
        })?;
        Ok(store)
    }

    pub fn open_or_adopt(workspace: &Path, id: &str) -> io::Result<Self> {
        let store = Self::location(workspace, id)?;
        if exists(&store.project.join(".soulforge"))? {
            Self::open(workspace, id)
        } else {
            Self::adopt(workspace, id)
        }
    }

    pub fn manifest_path(&self) -> PathBuf {
        self.project.join("job.json")
    }

    fn create_journal(&self) -> io::Result<()> {
        fs::create_dir(self.project.join(".soulforge"))?;
        fs::create_dir(&self.journal)
    }

    fn check_manifest(&self) -> io::Result<()> {
        directory(&self.project)?;
        let bytes = read_file(&self.manifest_path(), 4096)?;
        let job = JobManifest::from_json(&bytes).map_err(invalid)?;
        if job.id() != self.id {
            return Err(invalid("job manifest does not match its directory"));
        }
        Ok(())
    }

    fn records(&self) -> io::Result<Vec<JobEvent>> {
        directory(&self.project.join(".soulforge"))?;
        directory(&self.journal)?;
        let mut paths = Vec::new();
        let mut total = 0_u64;
        for entry in fs::read_dir(&self.journal)? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| invalid("invalid journal filename"))?;
            let metadata = fs::symlink_metadata(entry.path())?;
            if !metadata.is_file() || is_reparse(&metadata) {
                return Err(invalid("journal contains a non-regular entry"));
            }
            if name.starts_with(".pending-") {
                continue;
            }
            total = total
                .checked_add(metadata.len())
                .ok_or_else(|| invalid("journal size overflow"))?;
            if total > MAX_JOURNAL_BYTES as u64 || paths.len() >= MAX_EVENTS {
                return Err(invalid("journal storage limit exceeded"));
            }
            paths.push((name, entry.path()));
        }
        paths.sort_by(|left, right| left.0.cmp(&right.0));
        let mut events = Vec::with_capacity(paths.len());
        for (index, (name, path)) in paths.into_iter().enumerate() {
            if name != format!("{:08}.json", index + 1) {
                return Err(invalid("journal filenames are not contiguous"));
            }
            events.push(
                serde_json::from_slice(&read_file(&path, MAX_RECORD_BYTES)?).map_err(invalid)?,
            );
        }
        Ok(events)
    }

    pub fn events(&self) -> io::Result<Vec<JobEvent>> {
        let events = self.records()?;
        Project::replay(&self.id, &events)?;
        Ok(events)
    }

    pub fn project(&self) -> io::Result<Project> {
        let project = Project::replay(&self.id, &self.records()?)?;
        self.check_integrity(&project)?;
        Ok(project)
    }

    fn check_integrity(&self, project: &Project) -> io::Result<()> {
        self.check_manifest()?;
        let source =
            SourceSnapshot::from_bytes(&read_file(&self.project.join("source.py"), 1024 * 1024)?)?;
        if source != project.source {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                IntegrityViolation::SourceChanged,
            ));
        }
        for artifact in &project.artifacts {
            let bytes = self.artifact_bytes(artifact.kind)?;
            if snapshot(artifact.kind, &bytes) != *artifact {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    IntegrityViolation::ArtifactChanged(artifact.kind),
                ));
            }
            if artifact.kind == ArtifactKind::Cargo {
                self.check_native_history(project, &bytes)?;
            }
        }
        Ok(())
    }

    fn artifact_bytes(&self, kind: ArtifactKind) -> io::Result<Vec<u8>> {
        directory(&self.artifacts)?;
        if matches!(
            kind,
            ArtifactKind::Rust | ArtifactKind::Cargo | ArtifactKind::Contract
        ) {
            directory(&self.artifacts.join("draft"))?;
        }
        if kind == ArtifactKind::Rust {
            directory(&self.artifacts.join("draft/src"))?;
        }
        read_file(&self.artifacts.join(kind.path()), MAX_ARTIFACT_BYTES)
    }

    fn draft_artifacts(&self, source: &SourceSnapshot) -> io::Result<Vec<ArtifactSnapshot>> {
        let rust = self.artifact_bytes(ArtifactKind::Rust)?;
        let cargo = self.artifact_bytes(ArtifactKind::Cargo)?;
        let contract = self.artifact_bytes(ArtifactKind::Contract)?;
        let parsed = BehaviorContract::from_json(&contract).map_err(invalid)?;
        if parsed.source_sha256() != source.sha256 || parsed.rust_sha256() != sha256(&rust) {
            return Err(invalid(
                "draft contract does not match source and Rust bytes",
            ));
        }
        self.check_native_candidate(source, &cargo, &rust)?;
        Ok(vec![
            snapshot(ArtifactKind::Rust, &rust),
            snapshot(ArtifactKind::Cargo, &cargo),
            snapshot(ArtifactKind::Contract, &contract),
        ])
    }

    fn append(&self, event: EventData) -> io::Result<()> {
        self.append_before_commit(event, |_| Ok(()))
    }

    fn append_before_commit(
        &self,
        event: EventData,
        before_commit: impl FnOnce(&JobEvent) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut events = self.records()?;
        if events.len() >= MAX_EVENTS {
            return Err(invalid("journal event limit reached"));
        }
        let entry = JobEvent {
            version: "1".into(),
            sequence: events.len() as u64 + 1,
            timestamp_ms: timestamp_ms()?,
            job_id: self.id.clone(),
            event,
        };
        let mut bytes = serde_json::to_vec_pretty(&entry).map_err(invalid)?;
        bytes.push(b'\n');
        if bytes.len() > MAX_RECORD_BYTES {
            return Err(invalid("journal record exceeds 32 MB"));
        }
        events.push(entry);
        Project::replay(&self.id, &events)?;
        let current_size = fs::read_dir(&self.journal)?
            .try_fold(0_u64, |size, entry| -> io::Result<u64> {
                Ok(size + entry?.metadata()?.len())
            })?;
        if current_size + bytes.len() as u64 > MAX_JOURNAL_BYTES as u64 {
            return Err(invalid("journal storage limit reached"));
        }
        // For a fresh recovery, persist its lineage before publishing the
        // Imported event. Failed metadata writes cannot commit an import.
        before_commit(
            events
                .last()
                .ok_or_else(|| invalid("missing prepared journal entry"))?,
        )?;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(invalid)?
            .as_nanos();
        let temporary = self
            .journal
            .join(format!(".pending-{}-{nonce}", std::process::id()));
        write_new(&temporary, &bytes)?;
        // Publishing a hard link atomically fails if a committed filename already exists.
        let result = fs::hard_link(
            &temporary,
            self.journal.join(format!("{:08}.json", events.len())),
        );
        let _ = fs::remove_file(temporary);
        result
    }

    /// Reserve the single writer for this job. Readers only observe committed records.
    pub fn writer(&self) -> io::Result<JobWriter> {
        directory(&self.project.join(".soulforge"))?;
        let path = self.project.join(".soulforge/lock");
        let file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    "job is locked; another writer may be active; do not remove its lock while it is running",
                ));
            }
            Err(error) => return Err(error),
        };
        let mut lock = WriterLock {
            file: Some(file),
            path,
        };
        writeln!(
            lock.file.as_mut().expect("new lock file"),
            "pid={} timestamp_ms={}",
            std::process::id(),
            timestamp_ms()?
        )?;
        lock.file.as_ref().expect("new lock file").sync_all()?;
        Ok(JobWriter {
            store: self.clone(),
            _lock: lock,
        })
    }
}

fn snapshot(kind: ArtifactKind, bytes: &[u8]) -> ArtifactSnapshot {
    ArtifactSnapshot {
        kind,
        sha256: sha256(bytes),
        bytes: bytes.len() as u64,
    }
}

struct WriterLock {
    file: Option<fs::File>,
    path: PathBuf,
}
impl Drop for WriterLock {
    fn drop(&mut self) {
        self.file.take();
        let _ = fs::remove_file(&self.path);
    }
}

pub struct JobWriter {
    store: JobStore,
    _lock: WriterLock,
}

impl JobStore {
    // Shared read-only preconditions; a caller must still hold the writer lock to start.
    fn check_start(&self, project: &Project, action: JobAction) -> io::Result<()> {
        project.state.after(action)?;
        if project.active_action.is_some() {
            return Err(invalid(
                "job has an unfinished action; inspect events and use a fresh job ID",
            ));
        }
        // The legacy worker has no negotiated lock-aware native-assembly
        // verification/export protocol. Refuse before recording a start.
        if matches!(action, JobAction::Verify | JobAction::Export)
            && project
                .artifacts
                .iter()
                .any(|a| a.kind == ArtifactKind::Cargo)
            && assembly::is_native_cargo(&self.artifact_bytes(ArtifactKind::Cargo)?)
        {
            return Err(invalid(
                "native draft requires reviewed lock-aware verification/export integration; legacy worker is not authorized for it",
            ));
        }
        if project.revision as usize + 2 > MAX_EVENTS {
            return Err(invalid("journal has no room for another complete action"));
        }
        let journal_size = fs::read_dir(&self.journal)?
            .try_fold(0_u64, |size, entry| -> io::Result<u64> {
                Ok(size + entry?.metadata()?.len())
            })?;
        if journal_size > (MAX_JOURNAL_BYTES - MAX_RECORD_BYTES - 8192) as u64 {
            return Err(invalid("journal has no room for a complete action"));
        }
        let destination = match action {
            JobAction::Analyze => Some(self.artifacts.clone()),
            JobAction::Draft => Some(self.artifacts.join("draft")),
            JobAction::Export => Some(self.artifacts.join("verified.zip")),
            JobAction::Verify => None,
        };
        if let Some(path) = destination
            && exists(&path)?
        {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                format!("output already exists: {}", path.display()),
            ));
        }
        Ok(())
    }
}

impl JobWriter {
    pub fn start(&self, action: JobAction) -> io::Result<()> {
        let project = self.store.project()?;
        self.store.check_start(&project, action)?;
        self.store.append(EventData::Started { action })
    }

    /// Call only after the trusted worker exits successfully. Artifact presence alone is insufficient.
    pub fn complete(&self, action: JobAction, worker_stdout: &[u8]) -> io::Result<()> {
        let project = self.store.project()?;
        if project.active_action != Some(action) {
            return Err(invalid("no matching started action"));
        }
        let (artifacts, ir, verification) = match action {
            JobAction::Analyze => {
                let bytes = self.store.artifact_bytes(ArtifactKind::Analysis)?;
                (
                    vec![snapshot(ArtifactKind::Analysis, &bytes)],
                    Some(ProjectIr::from_analysis(
                        &self.store.id,
                        &project.source,
                        &bytes,
                    )?),
                    None,
                )
            }
            JobAction::Draft => (self.store.draft_artifacts(&project.source)?, None, None),
            JobAction::Verify => {
                if worker_stdout.len() > 16384 {
                    return Err(invalid("verification report exceeds 16 KiB"));
                }
                let report: VerificationReport =
                    serde_json::from_slice(worker_stdout).map_err(invalid)?;
                let rust = project
                    .artifacts
                    .iter()
                    .find(|artifact| artifact.kind == ArtifactKind::Rust)
                    .ok_or_else(|| invalid("missing Rust artifact"))?;
                report.validate(&project.source, rust)?;
                let contract = BehaviorContract::from_json(
                    &self.store.artifact_bytes(ArtifactKind::Contract)?,
                )
                .map_err(invalid)?;
                if report.stdout_sha256 != sha256(contract.expected_stdout().as_bytes()) {
                    return Err(invalid(
                        "verification output hash differs from the contract",
                    ));
                }
                (vec![], None, Some(report))
            }
            JobAction::Export => (
                vec![snapshot(
                    ArtifactKind::Archive,
                    &self.store.artifact_bytes(ArtifactKind::Archive)?,
                )],
                None,
                None,
            ),
        };
        self.store.append(EventData::Succeeded {
            action,
            artifacts,
            ir,
            verification,
        })
    }

    pub fn fail(&self, action: JobAction, message: &str) -> io::Result<()> {
        self.store.append(EventData::Failed {
            action,
            message: message.chars().take(2048).collect(),
        })
    }
}
