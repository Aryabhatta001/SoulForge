//! Integrated exact native greeting handoff under the job writer lock.
//! Separate from the legacy v1 Python/Rust verification contract.
use super::native_handoff_benchmark::{self, BenchmarkSummary, REPORT_LIMIT};
use super::{JobStore, exact_directory_entries, read_file, write_new};
use crate::project::{JobState, invalid, sha256};
use serde::Serialize;
use std::{fs, io, path::Path};

const DEST: &str = "native-handoff";
const LIMIT: usize = 8 * 1024 * 1024;
const QUALIFICATION: &str = "Exact native greeting handoff only: locked build, approved executable export and bounded repair receipts. Includes separately approved reported exact Python/Rust calibrated benchmark observations; digest checking is not measurement attestation; no v1 job promotion, general adapter, signature or release authority.";
const EVIDENCE: &[&str] = &[
    "package/job.json",
    "package/source.py",
    "package/analysis.json",
    "package/package-manifest.json",
    "package/draft/Cargo.toml",
    "package/draft/Cargo.lock",
    "package/draft/app-spec.json",
    "package/draft/contract.json",
    "package/draft/src/main.rs",
    "receipts/started.json",
    "receipts/container.json",
    "receipts/sandbox.json",
    "receipts/terminal.json",
    "receipts/cleanup.json",
    "receipts/result.json",
    "fixture-plan.json",
    "evidence-manifest.json",
];
const RUN: &[&str] = &[
    "started.json",
    "container.json",
    "sandbox.json",
    "terminal.json",
    "cleanup.json",
    "result.json",
];
const BINARY: &str = "soulforge-greeting-linux-x86_64";
const DIRS: &[&str] = &[
    "evidence",
    "evidence/package",
    "evidence/package/draft",
    "evidence/package/draft/src",
    "evidence/receipts",
    "binary",
    "repair",
];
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
    source_sha256: String,
    executable_sha256: String,
    benchmark: BenchmarkSummary,
    files: Vec<Entry>,
    qualification: &'static str,
}

#[derive(Serialize)]
pub struct NativeHandoffPlan {
    manifest_sha256: String,
    manifest: Manifest,
}

fn json<T: Serialize>(v: &T) -> io::Result<Vec<u8>> {
    serde_json::to_vec_pretty(v).map_err(invalid)
}

fn read_group(files: &mut Files, base: &Path, destination: &str, names: &[&str]) -> io::Result<()> {
    for name in names {
        files.push((
            format!("{destination}/{name}"),
            read_file(&base.join(name), LIMIT)?,
        ));
    }
    Ok(())
}

fn inspect_layout(root: &Path) -> io::Result<()> {
    exact_directory_entries(
        root,
        &[
            "evidence",
            "binary",
            "repair",
            "benchmark.json",
            "handoff-manifest.json",
        ],
    )?;
    exact_directory_entries(
        &root.join("evidence"),
        &[
            "package",
            "receipts",
            "fixture-plan.json",
            "evidence-manifest.json",
        ],
    )?;
    exact_directory_entries(
        &root.join("evidence/package"),
        &[
            "job.json",
            "source.py",
            "analysis.json",
            "package-manifest.json",
            "draft",
        ],
    )?;
    exact_directory_entries(
        &root.join("evidence/package/draft"),
        &[
            "Cargo.toml",
            "Cargo.lock",
            "app-spec.json",
            "contract.json",
            "src",
        ],
    )?;
    exact_directory_entries(&root.join("evidence/package/draft/src"), &["main.rs"])?;
    exact_directory_entries(&root.join("evidence/receipts"), RUN)?;
    let mut binary = RUN.to_vec();
    binary.extend([BINARY, "validated-report.json"]);
    exact_directory_entries(&root.join("binary"), &binary)?;
    let mut repair = RUN.to_vec();
    repair.extend([
        "diagnostic.jsonl",
        "repair-receipt.json",
        "validated-report.json",
    ]);
    exact_directory_entries(&root.join("repair"), &repair)?;
    Ok(())
}

impl JobStore {
    fn capture_handoff(&self, benchmark_bytes: &[u8]) -> io::Result<(NativeHandoffPlan, Files)> {
        let project = self.project()?;
        if project.state != JobState::Drafted
            || project.active_action.is_some()
            || project.verification.is_some()
        {
            return Err(invalid(
                "native handoff requires the same completed native draft",
            ));
        }
        let evidence = self.native_evidence_export_status()?;
        let binary = self.native_binary_export_status()?;
        let repair = self.native_repair_status()?;
        let binary_report = serde_json::to_value(&binary).map_err(invalid)?;
        let repair_report = serde_json::to_value(&repair).map_err(invalid)?;
        let mut files = Vec::new();
        read_group(
            &mut files,
            &self.artifacts.join("native-fixture-evidence"),
            "evidence",
            EVIDENCE,
        )?;
        let binary_root = self.artifacts.join("native-binary-export");
        read_group(&mut files, &binary_root, "binary", RUN)?;
        read_group(&mut files, &binary_root, "binary", &[BINARY])?;
        let repair_root = self.artifacts.join("native-repair-run");
        read_group(&mut files, &repair_root, "repair", RUN)?;
        read_group(
            &mut files,
            &repair_root,
            "repair",
            &["diagnostic.jsonl", "repair-receipt.json"],
        )?;
        files.push(("binary/validated-report.json".into(), json(&binary)?));
        files.push(("repair/validated-report.json".into(), json(&repair)?));
        let executable = files
            .iter()
            .find(|(p, _)| p == &format!("binary/{BINARY}"))
            .ok_or_else(|| invalid("handoff binary missing"))?;
        let executable_sha256 = sha256(&executable.1);
        if binary_report["fixture"]["artifact_sha256"] != executable_sha256
            || repair_report["fixture"]["artifact_sha256"] != executable_sha256
            || binary_report["fixture"]["stdout_sha256"]
                != repair_report["fixture"]["stdout_sha256"]
            || self.project()? != project
            || json(&self.native_evidence_export_status()?)? != json(&evidence)?
            || json(&self.native_binary_export_status()?)? != json(&binary)?
            || json(&self.native_repair_status()?)? != json(&repair)?
        {
            return Err(invalid("native handoff evidence changed or disagrees"));
        }
        let stdout = binary_report["fixture"]["stdout_sha256"]
            .as_str()
            .ok_or_else(|| invalid("native stdout missing"))?;
        let benchmark = native_handoff_benchmark::validate(
            benchmark_bytes,
            &project.source.sha256,
            &executable_sha256,
            executable.1.len(),
            stdout,
        )?;
        files.push(("benchmark.json".into(), benchmark_bytes.to_vec()));
        let manifest = Manifest {
            version: "1",
            authority: "none",
            state: "local_native_handoff_only",
            job_id: project.id,
            revision: project.revision,
            source_sha256: project.source.sha256,
            executable_sha256,
            benchmark,
            files: files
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
            NativeHandoffPlan {
                manifest_sha256,
                manifest,
            },
            files,
        ))
    }

    pub fn native_handoff_plan(&self, benchmark: &Path) -> io::Result<NativeHandoffPlan> {
        let bytes = read_file(benchmark, REPORT_LIMIT)?;
        let plan = self.capture_handoff(&bytes)?.0;
        if read_file(benchmark, REPORT_LIMIT)? != bytes {
            return Err(invalid("benchmark report changed during planning"));
        }
        Ok(plan)
    }

    /// Publish fixed verified files only after approval of their manifest.
    /// Never overwrite or run the executable. A partial directory is not valid.
    pub fn export_native_handoff(
        &self,
        approved: bool,
        expected: &str,
        benchmark: &Path,
    ) -> io::Result<NativeHandoffPlan> {
        if !approved {
            return Err(invalid("explicit native handoff approval required"));
        }
        let _writer = self.writer()?;
        let bytes = read_file(benchmark, REPORT_LIMIT)?;
        let (plan, files) = self.capture_handoff(&bytes)?;
        if plan.manifest_sha256 != expected {
            return Err(invalid("reviewed native handoff manifest differs"));
        }
        let root = self.artifacts.join(DEST);
        fs::create_dir(&root)?;
        for dir in DIRS {
            fs::create_dir(root.join(dir))?;
        }
        for (name, bytes) in &files {
            write_new(&root.join(name), bytes)?;
        }
        let (fresh, observed) = self.capture_handoff(&bytes)?;
        if fresh.manifest_sha256 != expected
            || observed != files
            || read_file(benchmark, REPORT_LIMIT)? != bytes
        {
            return Err(invalid("native handoff inputs changed; export incomplete"));
        }
        write_new(&root.join("handoff-manifest.json"), &json(&plan.manifest)?)?;
        self.native_handoff_status()
    }

    pub fn native_handoff_status(&self) -> io::Result<NativeHandoffPlan> {
        let root = self.artifacts.join(DEST);
        inspect_layout(&root)?;
        let bytes = read_file(&root.join("benchmark.json"), REPORT_LIMIT)?;
        let (plan, files) = self.capture_handoff(&bytes)?;
        for (name, bytes) in &files {
            if read_file(&root.join(name), LIMIT)? != *bytes {
                return Err(invalid("native handoff file differs"));
            }
        }
        if read_file(&root.join("handoff-manifest.json"), 32 * 1024)? != json(&plan.manifest)? {
            return Err(invalid("native handoff manifest differs"));
        }
        let (fresh, observed) = self.capture_handoff(&bytes)?;
        if fresh.manifest_sha256 != plan.manifest_sha256 || observed != files {
            return Err(invalid("native handoff evidence changed during inspection"));
        }
        Ok(plan)
    }
}
