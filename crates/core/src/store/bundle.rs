//! Separate, versioned multi-file source snapshot. No v1 job transition or source execution.
use super::{directory, exists, read_file, write_new};
use crate::{
    contracts::{JobManifest, path_label},
    project::{invalid, is_digest, sha256},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};

const MANIFEST_LIMIT: usize = 64 * 1024;
const FILE_LIMIT: usize = 128 * 1024;
const TOTAL_LIMIT: usize = 2 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BundleFile {
    pub path: String,
    pub sha256: String,
    pub bytes: usize,
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: String,
    bundle_id: String,
    entry: String,
    files: Vec<BundleFile>,
}
impl Manifest {
    fn parse(bytes: &[u8]) -> io::Result<Self> {
        let m: Self = serde_json::from_slice(bytes).map_err(invalid)?;
        JobManifest::new(&m.bundle_id).map_err(invalid)?;
        if m.version != "1"
            || !(1..=32).contains(&m.files.len())
            || !path_label(&m.entry)
            || !m.files.iter().any(|f| f.path == m.entry)
            || m.files.windows(2).any(|w| w[0].path >= w[1].path)
            || m.files.iter().any(|f| {
                !path_label(&f.path)
                    || f.path.split('/').count() > 8
                    || !is_digest(&f.sha256)
                    || f.bytes > FILE_LIMIT
            })
            || m.files.iter().map(|f| f.bytes).sum::<usize>() > TOTAL_LIMIT
        {
            return Err(invalid(
                "invalid source bundle identity, scope, order or byte limits",
            ));
        }
        Ok(m)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BundleReceipt {
    pub version: String,
    pub bundle_id: String,
    pub state: String,
    pub manifest_sha256: String,
    pub entry: String,
    pub files: Vec<BundleFile>,
    pub total_bytes: usize,
}
fn receipt(m: &Manifest, bytes: &[u8]) -> BundleReceipt {
    BundleReceipt {
        version: "1".into(),
        bundle_id: m.bundle_id.clone(),
        state: "imported_bundle".into(),
        manifest_sha256: sha256(bytes),
        entry: m.entry.clone(),
        files: m.files.clone(),
        total_bytes: m.files.iter().map(|f| f.bytes).sum(),
    }
}
fn source_at(root: &Path, label: &str) -> io::Result<Vec<u8>> {
    // The manifest has already bounded and validated each relative component.
    // No directory traversal/scanning of the source root; read only named files.
    directory(root)?;
    let mut p = root.to_path_buf();
    let mut parts = label.split('/').peekable();
    while let Some(part) = parts.next() {
        p.push(part);
        if parts.peek().is_some() {
            directory(&p)?;
        }
    }
    let data = read_file(&p, FILE_LIMIT)?;
    std::str::from_utf8(&data).map_err(invalid)?;
    Ok(data)
}
fn ensure_workspace_bundles(workspace: &Path, create: bool) -> io::Result<PathBuf> {
    directory(workspace)?;
    directory(&workspace.join("projects"))?;
    directory(&workspace.join("artifacts"))?;
    let root = workspace.join("bundles");
    if create && !exists(&root)? {
        fs::create_dir(&root)?;
    }
    directory(&root)?;
    Ok(root)
}
fn expected_children(m: &Manifest) -> BTreeMap<PathBuf, BTreeSet<String>> {
    let mut dirs = BTreeMap::<PathBuf, BTreeSet<String>>::new();
    for f in &m.files {
        let mut parent = PathBuf::new();
        let mut parts = f.path.split('/').peekable();
        while let Some(part) = parts.next() {
            dirs.entry(parent.clone())
                .or_default()
                .insert(part.to_string());
            if parts.peek().is_some() {
                parent.push(part);
            }
        }
    }
    dirs
}
fn check_files(root: &Path, m: &Manifest) -> io::Result<()> {
    for (path, expected) in expected_children(m) {
        let dir = root.join(path);
        directory(&dir)?;
        let mut found = BTreeSet::new();
        for e in fs::read_dir(dir)? {
            let name = e?
                .file_name()
                .into_string()
                .map_err(|_| invalid("invalid bundle filename"))?;
            if !expected.contains(&name) || !found.insert(name) {
                return Err(invalid("unexpected or duplicate bundle entry"));
            }
        }
        if found != expected {
            return Err(invalid("missing bundle entry"));
        }
    }
    for f in &m.files {
        let data = source_at(root, &f.path)?;
        if data.len() != f.bytes || sha256(&data) != f.sha256 {
            return Err(invalid("bundle file differs from committed snapshot"));
        }
    }
    Ok(())
}
/// Copy approved named UTF-8 Python sources once into a separate bundle.
/// Reject stale manifest hashes before reserving destination. No worker/code runs.
pub fn import_bundle(
    workspace: &Path,
    root: &Path,
    manifest_path: &Path,
    approved: bool,
    expected: &str,
) -> io::Result<BundleReceipt> {
    if !approved || !is_digest(expected) {
        return Err(invalid(
            "explicit bundle approval and exact manifest digest required",
        ));
    }
    let bytes = read_file(manifest_path, MANIFEST_LIMIT)?;
    if sha256(&bytes) != expected {
        return Err(invalid("approved bundle manifest digest differs"));
    }
    let m = Manifest::parse(&bytes)?;
    let mut captured = Vec::new();
    for f in &m.files {
        let data = source_at(root, &f.path)?;
        if data.len() != f.bytes || sha256(&data) != f.sha256 {
            return Err(invalid("source bytes differ from approved bundle manifest"));
        }
        captured.push(data);
    }
    if read_file(manifest_path, MANIFEST_LIMIT)? != bytes {
        return Err(invalid("manifest changed during capture"));
    }
    let base = ensure_workspace_bundles(workspace, true)?;
    let bundle = base.join(format!("bundle-{}", m.bundle_id));
    // create_dir is the exclusive reservation; incomplete directories remain
    // inspectable as incomplete and cannot be overwritten or inferred complete.
    fs::create_dir(&bundle)?;
    let files = bundle.join("files");
    fs::create_dir(&files)?;
    for (f, data) in m.files.iter().zip(captured) {
        let mut p = files.clone();
        let mut parts = f.path.split('/').peekable();
        while let Some(part) = parts.next() {
            p.push(part);
            if parts.peek().is_some() {
                if !exists(&p)? {
                    fs::create_dir(&p)?;
                }
                directory(&p)?;
            }
        }
        write_new(&p, &data)?;
    }
    write_new(&bundle.join("manifest.json"), &bytes)?;
    check_files(&files, &m)?;
    let committed = receipt(&m, &bytes);
    write_new(
        &bundle.join("receipt.json"),
        &serde_json::to_vec_pretty(&committed).map_err(invalid)?,
    )?;
    bundle_status(workspace, &m.bundle_id)
}
pub fn bundle_status(workspace: &Path, id: &str) -> io::Result<BundleReceipt> {
    JobManifest::new(id).map_err(invalid)?;
    let base = ensure_workspace_bundles(workspace, false)?;
    let bundle = base.join(format!("bundle-{id}"));
    directory(&bundle)?;
    let bytes = read_file(&bundle.join("manifest.json"), MANIFEST_LIMIT)?;
    let m = Manifest::parse(&bytes)?;
    if m.bundle_id != id {
        return Err(invalid("bundle manifest identity differs"));
    }
    let committed: BundleReceipt =
        serde_json::from_slice(&read_file(&bundle.join("receipt.json"), MANIFEST_LIMIT)?)
            .map_err(invalid)?;
    if committed != receipt(&m, &bytes) {
        return Err(invalid("bundle receipt differs"));
    }
    check_files(&bundle.join("files"), &m)?;
    Ok(committed)
}

#[derive(Serialize)]
pub struct BundleGraph {
    pub bundle_id: String,
    pub bundle_manifest_sha256: String,
    pub plan: crate::contracts::GraphPlan,
}
pub fn bundle_graph(workspace: &Path, id: &str, path: &Path) -> io::Result<BundleGraph> {
    let before = bundle_status(workspace, id)?;
    let mut plan = crate::contracts::graph_plan(path).map_err(invalid)?;
    plan.ensure_bundle(&before)?;
    if bundle_status(workspace, id)? != before {
        return Err(invalid("bundle changed during graph inspection"));
    }
    Ok(BundleGraph {
        bundle_id: id.into(),
        bundle_manifest_sha256: before.manifest_sha256,
        plan,
    })
}
