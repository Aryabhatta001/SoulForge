//! Reproducible source-only package for the exact committed native bundle.
use super::{bundle_candidate_status, bundle_status, directory, read_file, write_new};
use crate::project::{invalid, sha256};
use serde::Serialize;
use std::{fs, io, path::Path};

const PATHS: [&str; 12] = [
    "manifest.json",
    "receipt.json",
    "files/main.py",
    "files/greetings.py",
    "candidate/receipt.json",
    "candidate/files/Cargo.toml",
    "candidate/files/Cargo.lock",
    "candidate/files/src/main.rs",
    "candidate/files/src/greetings.rs",
    "candidate/files/graph.json",
    "candidate/files/app-spec.json",
    "candidate/files/expected-stdout.txt",
];
#[derive(Serialize)]
struct Entry {
    path: &'static str,
    sha256: String,
    bytes: usize,
}
#[derive(Serialize)]
struct Manifest {
    version: &'static str,
    state: &'static str,
    bundle_id: &'static str,
    candidate_receipt_sha256: String,
    files: Vec<Entry>,
    qualification: &'static str,
}
#[derive(Serialize)]
pub struct SourcePackagePlan {
    manifest_sha256: String,
    manifest: Manifest,
}
impl SourcePackagePlan {
    pub(super) fn manifest_sha256(&self) -> &str {
        &self.manifest_sha256
    }
    pub(super) fn candidate_receipt_sha256(&self) -> &str {
        &self.manifest.candidate_receipt_sha256
    }
}
type Captured = Vec<(&'static str, Vec<u8>)>;
fn capture(workspace: &Path, id: &str) -> io::Result<(SourcePackagePlan, Captured)> {
    let source = bundle_status(workspace, id)?;
    bundle_candidate_status(workspace, id)?;
    if id != "greeting" {
        return Err(invalid("source package requires exact greeting candidate"));
    }
    let base = workspace.join("bundles/bundle-greeting");
    let mut files = Vec::new();
    for p in PATHS {
        files.push((p, read_file(&base.join(p), 128 * 1024)?));
    }
    if bundle_status(workspace, id)? != source {
        return Err(invalid("bundle changed during package capture"));
    }
    bundle_candidate_status(workspace, id)?;
    for (p, b) in &files {
        if read_file(&base.join(p), 128 * 1024)? != *b {
            return Err(invalid("package source changed"));
        }
    }
    let manifest = Manifest {
        version: "1",
        state: "source_only_unverified_package",
        bundle_id: "greeting",
        candidate_receipt_sha256: sha256(&files[4].1),
        files: files
            .iter()
            .map(|(p, b)| Entry {
                path: p,
                sha256: sha256(b),
                bytes: b.len(),
            })
            .collect(),
        qualification: "Reproducible source and report bytes for the known unverified bundle. No executable, signature, behavior verification, export approval or release.",
    };
    let manifest_sha256 = sha256(&serde_json::to_vec_pretty(&manifest).map_err(invalid)?);
    Ok((
        SourcePackagePlan {
            manifest_sha256,
            manifest,
        },
        files,
    ))
}
pub fn bundle_package_plan(workspace: &Path, id: &str) -> io::Result<SourcePackagePlan> {
    Ok(capture(workspace, id)?.0)
}
fn check_package(path: &Path, plan: &SourcePackagePlan, files: &Captured) -> io::Result<()> {
    for (p, b) in files {
        if read_file(&path.join(p), 128 * 1024)? != *b {
            return Err(invalid("package file bytes differ"));
        }
    }
    let expected = serde_json::to_vec_pretty(&plan.manifest).map_err(invalid)?;
    if read_file(&path.join("package-manifest.json"), 64 * 1024)? != expected {
        return Err(invalid("package manifest differs"));
    }
    let dirs = [
        (
            "",
            &[
                "manifest.json",
                "receipt.json",
                "files",
                "candidate",
                "package-manifest.json",
            ][..],
        ),
        ("files", &["main.py", "greetings.py"][..]),
        ("candidate", &["receipt.json", "files"][..]),
        (
            "candidate/files",
            &[
                "Cargo.toml",
                "Cargo.lock",
                "src",
                "graph.json",
                "app-spec.json",
                "expected-stdout.txt",
            ][..],
        ),
        ("candidate/files/src", &["main.rs", "greetings.rs"][..]),
    ];
    for (p, names) in dirs {
        let dir = path.join(p);
        directory(&dir)?;
        let mut actual = fs::read_dir(dir)?
            .map(|e| e.map(|e| e.file_name()))
            .collect::<Result<Vec<_>, _>>()?;
        actual.sort();
        let mut expected = names
            .iter()
            .map(std::ffi::OsString::from)
            .collect::<Vec<_>>();
        expected.sort();
        if actual != expected {
            return Err(invalid("package file set differs"));
        }
    }
    Ok(())
}
pub fn bundle_package_status(workspace: &Path, id: &str) -> io::Result<SourcePackagePlan> {
    let (plan, files) = capture(workspace, id)?;
    let path = workspace.join("bundles/bundle-greeting/source-package");
    directory(&path)?;
    for p in [
        "files",
        "candidate",
        "candidate/files",
        "candidate/files/src",
    ] {
        directory(&path.join(p))?
    }
    check_package(&path, &plan, &files)?;
    Ok(plan)
}
pub fn bundle_package(
    workspace: &Path,
    id: &str,
    approved: bool,
    manifest_sha256: &str,
) -> io::Result<SourcePackagePlan> {
    let (plan, files) = capture(workspace, id)?;
    if !approved || plan.manifest_sha256 != manifest_sha256 {
        return Err(invalid(
            "explicit approval and exact package manifest fingerprint required",
        ));
    }
    let path = workspace.join("bundles/bundle-greeting/source-package");
    fs::create_dir(&path)?;
    for p in [
        "files",
        "candidate",
        "candidate/files",
        "candidate/files/src",
    ] {
        fs::create_dir(path.join(p))?
    }
    for (p, b) in &files {
        write_new(&path.join(p), b)?
    }
    let (fresh, _) = capture(workspace, id)?;
    if fresh.manifest_sha256 != plan.manifest_sha256 {
        return Err(invalid("package source changed; output remains incomplete"));
    }
    write_new(
        &path.join("package-manifest.json"),
        &serde_json::to_vec_pretty(&plan.manifest).map_err(invalid)?,
    )?;
    bundle_package_status(workspace, id)
}
