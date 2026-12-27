//! Local export of exact native greeting source and validated fixture receipts.
//! No executable, subprocess, general verification or release authority.
use super::{JobStore, directory, exact_directory_entries, read_file, write_new};
use crate::project::{invalid, sha256};
use serde::Serialize;
use std::{fs, io, path::Path};

const PACKAGE_FILES: [&str; 9] = [
    "job.json",
    "source.py",
    "analysis.json",
    "package-manifest.json",
    "draft/Cargo.toml",
    "draft/Cargo.lock",
    "draft/app-spec.json",
    "draft/contract.json",
    "draft/src/main.rs",
];
const RECEIPTS: [&str; 6] = [
    "started.json",
    "container.json",
    "sandbox.json",
    "terminal.json",
    "cleanup.json",
    "result.json",
];
const QUALIFICATION: &str = "Local, exact native greeting source and fixture observation evidence only; no binary, original execution evidence, general verification/export, signature, or release authority.";
type Files = Vec<(String, Vec<u8>)>;

#[derive(Serialize)]
struct Entry {
    path: String,
    bytes: usize,
    sha256: String,
}
#[derive(Serialize)]
struct Manifest {
    version: &'static str,
    authority: &'static str,
    state: &'static str,
    job_id: String,
    revision: u64,
    files: Vec<Entry>,
    qualification: &'static str,
}
#[derive(Serialize)]
pub struct NativeEvidenceExportPlan {
    manifest_sha256: String,
    manifest: Manifest,
}

fn json<T: Serialize>(value: &T) -> io::Result<Vec<u8>> {
    serde_json::to_vec_pretty(value).map_err(invalid)
}

fn read_inputs(base: &Path) -> io::Result<Files> {
    directory(base)?;
    let package = base.join("native-source-package");
    let run = base.join("native-fixture-run");
    exact_directory_entries(
        &package,
        &[
            "job.json",
            "source.py",
            "analysis.json",
            "package-manifest.json",
            "draft",
        ],
    )?;
    exact_directory_entries(
        &package.join("draft"),
        &[
            "Cargo.toml",
            "Cargo.lock",
            "app-spec.json",
            "contract.json",
            "src",
        ],
    )?;
    exact_directory_entries(&package.join("draft/src"), &["main.rs"])?;
    exact_directory_entries(
        &run,
        &[
            "started.json",
            "container.json",
            "sandbox.json",
            "terminal.json",
            "cleanup.json",
            "result.json",
            "docker-config",
        ],
    )?;
    exact_directory_entries(&run.join("docker-config"), &[])?;
    let mut files = Vec::new();
    for name in PACKAGE_FILES {
        files.push((
            format!("package/{name}"),
            read_file(&package.join(name), 128 * 1024)?,
        ));
    }
    for name in RECEIPTS {
        files.push((
            format!("receipts/{name}"),
            read_file(&run.join(name), 4096)?,
        ));
    }
    Ok(files)
}

impl JobStore {
    fn capture_native_evidence(&self) -> io::Result<(NativeEvidenceExportPlan, Files)> {
        let project = self.project()?;
        let files = read_inputs(&self.artifacts)?;
        let package = self.native_source_package_status()?;
        let plan = self.native_fixture_plan()?;
        let result = self.native_fixture_status()?;
        let plan_value = serde_json::to_value(&plan).map_err(invalid)?;
        let result_value = serde_json::to_value(&result).map_err(invalid)?;
        if plan_value["plan_sha256"] != result_value["plan_sha256"]
            || plan_value["plan"]["package_manifest_sha256"] != package.manifest_sha256()
            || plan_value["plan"]["job_id"] != project.id
            || plan_value["plan"]["revision"] != project.revision
        {
            return Err(invalid(
                "fixture plan, package and result identities differ",
            ));
        }
        let mut current = read_inputs(&self.artifacts)?;
        if files != current || self.project()? != project {
            return Err(invalid("fixture evidence changed during export capture"));
        }
        let raw_result = current
            .iter()
            .find(|(name, _)| name == "receipts/result.json")
            .ok_or_else(|| invalid("missing fixture result"))?;
        if raw_result.1 != json(&result)? {
            return Err(invalid("fixture result bytes differ from validated result"));
        }
        let raw_package = current
            .iter()
            .find(|(name, _)| name == "package/package-manifest.json")
            .ok_or_else(|| invalid("missing source package manifest"))?;
        if sha256(&raw_package.1) != package.manifest_sha256() {
            return Err(invalid("source manifest identity differs"));
        }
        current.push(("fixture-plan.json".into(), json(&plan)?));
        let manifest = Manifest {
            version: "1",
            authority: "none",
            state: "local_native_fixture_evidence_only",
            job_id: project.id,
            revision: project.revision,
            files: current
                .iter()
                .map(|(path, bytes)| Entry {
                    path: path.clone(),
                    bytes: bytes.len(),
                    sha256: sha256(bytes),
                })
                .collect(),
            qualification: QUALIFICATION,
        };
        let manifest_sha256 = sha256(&json(&manifest)?);
        Ok((
            NativeEvidenceExportPlan {
                manifest_sha256,
                manifest,
            },
            current,
        ))
    }

    pub fn native_evidence_export_plan(&self) -> io::Result<NativeEvidenceExportPlan> {
        Ok(self.capture_native_evidence()?.0)
    }

    pub fn export_native_evidence(
        &self,
        approved: bool,
        expected: &str,
    ) -> io::Result<NativeEvidenceExportPlan> {
        if !approved {
            return Err(invalid(
                "explicit fixture evidence export approval required",
            ));
        }
        let _writer = self.writer()?;
        let (plan, files) = self.capture_native_evidence()?;
        if plan.manifest_sha256 != expected {
            return Err(invalid("reviewed evidence manifest differs"));
        }
        let path = self.artifacts.join("native-fixture-evidence");
        fs::create_dir(&path)?;
        for dir in ["package", "package/draft", "package/draft/src", "receipts"] {
            fs::create_dir(path.join(dir))?;
        }
        for (name, bytes) in &files {
            write_new(&path.join(name), bytes)?;
        }
        let (fresh, current) = self.capture_native_evidence()?;
        if fresh.manifest_sha256 != expected || current != files {
            return Err(invalid("fixture evidence changed; export incomplete"));
        }
        write_new(&path.join("evidence-manifest.json"), &json(&plan.manifest)?)?;
        self.native_evidence_export_status()
    }

    pub fn native_evidence_export_status(&self) -> io::Result<NativeEvidenceExportPlan> {
        let (plan, files) = self.capture_native_evidence()?;
        let path = self.artifacts.join("native-fixture-evidence");
        exact_directory_entries(
            &path,
            &[
                "package",
                "receipts",
                "fixture-plan.json",
                "evidence-manifest.json",
            ],
        )?;
        exact_directory_entries(
            &path.join("package"),
            &[
                "job.json",
                "source.py",
                "analysis.json",
                "package-manifest.json",
                "draft",
            ],
        )?;
        exact_directory_entries(
            &path.join("package/draft"),
            &[
                "Cargo.toml",
                "Cargo.lock",
                "app-spec.json",
                "contract.json",
                "src",
            ],
        )?;
        exact_directory_entries(&path.join("package/draft/src"), &["main.rs"])?;
        exact_directory_entries(&path.join("receipts"), &RECEIPTS)?;
        for (name, bytes) in &files {
            if read_file(&path.join(name), 128 * 1024)? != *bytes {
                return Err(invalid("exported fixture evidence bytes differ"));
            }
        }
        if read_file(&path.join("evidence-manifest.json"), 16 * 1024)? != json(&plan.manifest)? {
            return Err(invalid("fixture evidence export manifest differs"));
        }
        let (fresh, current) = self.capture_native_evidence()?;
        if fresh.manifest_sha256 != plan.manifest_sha256 || current != files {
            return Err(invalid("fixture evidence changed during status"));
        }
        Ok(plan)
    }
}
