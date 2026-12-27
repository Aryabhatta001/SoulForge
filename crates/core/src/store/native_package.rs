//! Source-only package for the exact reviewed single-job native greeting.
//! No compiler, worker, Docker, subprocess, v1 Verify/Export or state change.
use super::{JobStore, directory, exact_directory_entries, read_file, write_new};
use crate::{
    contracts::JobManifest,
    project::{JobState, SourceSnapshot, invalid, sha256},
};
use serde::Serialize;
use std::{fs, io, path::PathBuf};

const MAX_FILE: usize = 128 * 1024;
const PROJECT_PATHS: [&str; 2] = ["job.json", "source.py"];
const ARTIFACT_PATHS: [&str; 6] = [
    "analysis.json",
    "draft/Cargo.toml",
    "draft/Cargo.lock",
    "draft/app-spec.json",
    "draft/contract.json",
    "draft/src/main.rs",
];

#[derive(Serialize)]
struct Entry {
    path: &'static str,
    bytes: usize,
    sha256: String,
}

#[derive(Serialize)]
struct Manifest {
    version: &'static str,
    state: &'static str,
    authority: &'static str,
    job_id: String,
    revision: u64,
    approved_assembly_revision: u64,
    source_sha256: String,
    files: Vec<Entry>,
    qualification: &'static str,
}

#[derive(Serialize)]
pub struct NativeSourcePackagePlan {
    manifest_sha256: String,
    manifest: Manifest,
}

impl NativeSourcePackagePlan {
    pub(super) fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }
}

type Captured = Vec<(&'static str, Vec<u8>)>;

impl JobStore {
    fn native_package_path(&self) -> PathBuf {
        self.artifacts.join("native-source-package")
    }

    fn capture_native_package(&self) -> io::Result<(NativeSourcePackagePlan, Captured)> {
        let project = self.project()?;
        if project.state != JobState::Drafted
            || project.active_action.is_some()
            || project.verification.is_some()
        {
            return Err(invalid(
                "source package requires a completed native unverified draft",
            ));
        }
        let evidence = self
            .native_review_evidence(&project)?
            .ok_or_else(|| invalid("source package requires the exact native greeting"))?;
        if evidence.committed_revision != project.revision {
            return Err(invalid(
                "source package revision differs from committed native assembly",
            ));
        }
        let mut files = Vec::new();
        for name in PROJECT_PATHS {
            files.push((name, read_file(&self.project.join(name), MAX_FILE)?));
        }
        for name in ARTIFACT_PATHS {
            files.push((name, read_file(&self.artifacts.join(name), MAX_FILE)?));
        }
        let get = |name: &str| {
            files
                .iter()
                .find(|(path, _)| *path == name)
                .map(|(_, bytes)| bytes.as_slice())
                .ok_or_else(|| invalid("missing fixed package input"))
        };
        if JobManifest::from_json(get("job.json")?)
            .map_err(invalid)?
            .id()
            != project.id
            || SourceSnapshot::from_bytes(get("source.py")?)? != project.source
            || sha256(get("draft/Cargo.lock")?) != evidence.cargo_lock_sha256
            || sha256(get("draft/app-spec.json")?) != evidence.spec_sha256
        {
            return Err(invalid("source package input identity differs"));
        }
        for artifact in &project.artifacts {
            let bytes = get(artifact.kind.path())?;
            if artifact.bytes != bytes.len() as u64 || artifact.sha256 != sha256(bytes) {
                return Err(invalid(
                    "source package artifact differs from committed journal",
                ));
            }
        }
        if self.project()? != project {
            return Err(invalid("job changed during package capture"));
        }
        for (name, bytes) in &files {
            let path = if PROJECT_PATHS.contains(name) {
                self.project.join(name)
            } else {
                self.artifacts.join(name)
            };
            if read_file(&path, MAX_FILE)? != *bytes {
                return Err(invalid("source package input changed during capture"));
            }
        }

        let manifest = Manifest {
            version: "1",
            state: "source_only_unverified_native_package",
            authority: "none",
            job_id: project.id,
            revision: project.revision,
            approved_assembly_revision: evidence.approved_revision,
            source_sha256: project.source.sha256,
            files: files
                .iter()
                .map(|(name, bytes)| Entry {
                    path: name,
                    bytes: bytes.len(),
                    sha256: sha256(bytes),
                })
                .collect(),
            qualification: "Exact reviewed single-job native greeting source package only. No executable, behavior verification, export approval, signature, or release.",
        };
        let manifest_sha256 = sha256(&serde_json::to_vec_pretty(&manifest).map_err(invalid)?);
        Ok((
            NativeSourcePackagePlan {
                manifest_sha256,
                manifest,
            },
            files,
        ))
    }

    /// Inspect the expected source-only package without reserving output.
    pub fn native_source_package_plan(&self) -> io::Result<NativeSourcePackagePlan> {
        Ok(self.capture_native_package()?.0)
    }

    /// Explicitly approved exact package, separate from the reviewed draft.
    /// A write failure retains the partial destination; no replacement.
    pub fn native_source_package(
        &self,
        approved: bool,
        expected: &str,
    ) -> io::Result<NativeSourcePackagePlan> {
        if !approved {
            return Err(invalid("explicit source package approval required"));
        }
        let _writer = self.writer()?;
        let (plan, files) = self.capture_native_package()?;
        if plan.manifest_sha256 != expected {
            return Err(invalid("reviewed source package manifest differs"));
        }
        let path = self.native_package_path();
        fs::create_dir(&path)?;
        fs::create_dir(path.join("draft"))?;
        fs::create_dir(path.join("draft/src"))?;
        for (name, bytes) in &files {
            write_new(&path.join(name), bytes)?;
        }
        let (fresh, _) = self.capture_native_package()?;
        if fresh.manifest_sha256 != plan.manifest_sha256 {
            return Err(invalid("source package changed; output remains incomplete"));
        }
        write_new(
            &path.join("package-manifest.json"),
            &serde_json::to_vec_pretty(&plan.manifest).map_err(invalid)?,
        )?;
        self.native_source_package_status()
    }

    /// Verify exact package bytes and file sets against the live committed job.
    /// No package is considered verified application output or release evidence.
    pub fn native_source_package_status(&self) -> io::Result<NativeSourcePackagePlan> {
        let (plan, files) = self.capture_native_package()?;
        let path = self.native_package_path();
        directory(&path)?;
        exact_directory_entries(
            &path,
            &[
                "job.json",
                "source.py",
                "analysis.json",
                "draft",
                "package-manifest.json",
            ],
        )?;
        exact_directory_entries(
            &path.join("draft"),
            &[
                "Cargo.toml",
                "Cargo.lock",
                "app-spec.json",
                "contract.json",
                "src",
            ],
        )?;
        exact_directory_entries(&path.join("draft/src"), &["main.rs"])?;
        for (name, bytes) in &files {
            if read_file(&path.join(name), MAX_FILE)? != *bytes {
                return Err(invalid("native source package bytes differ"));
            }
        }
        if read_file(&path.join("package-manifest.json"), 16 * 1024)?
            != serde_json::to_vec_pretty(&plan.manifest).map_err(invalid)?
        {
            return Err(invalid("native source package manifest differs"));
        }
        if self.capture_native_package()?.0.manifest_sha256 != plan.manifest_sha256 {
            return Err(invalid(
                "native source package input changed during inspection",
            ));
        }
        Ok(plan)
    }
}
