//! Bounded graph and exact dependency-lock planning; no filesystem traversal or package resolution.
use super::{ContractError, read_regular_file};
use crate::project::{is_digest, sha256};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

const MAX_BYTES: usize = 64 * 1024;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Graph {
    version: String,
    entry_module: String,
    modules: Vec<Module>,
    dependencies: Vec<Dependency>,
    allowlist: Vec<Dependency>,
    unresolved_imports: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Module {
    id: String,
    relative_path: String,
    source_sha256: String,
    imports: Vec<String>,
}
#[derive(Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Dependency {
    name: String,
    version: String,
    sha256: String,
    license: String,
}
fn key(s: &str) -> bool {
    (1..=48).contains(&s.len())
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}
pub(crate) fn path_label(s: &str) -> bool {
    s.len() <= 128
        && s.strip_suffix(".py").is_some_and(|stem| {
            stem.split('/').all(|part| {
                key(part)
                    && !matches!(
                        part,
                        "con"
                            | "prn"
                            | "aux"
                            | "nul"
                            | "com1"
                            | "com2"
                            | "com3"
                            | "com4"
                            | "com5"
                            | "com6"
                            | "com7"
                            | "com8"
                            | "com9"
                            | "lpt1"
                            | "lpt2"
                            | "lpt3"
                            | "lpt4"
                            | "lpt5"
                            | "lpt6"
                            | "lpt7"
                            | "lpt8"
                            | "lpt9"
                    )
            })
        })
}
impl Dependency {
    fn valid(&self) -> bool {
        let v = self.version.split('.').collect::<Vec<_>>();
        key(&self.name)
            && v.len() == 3
            && v.iter().all(|n| {
                !n.is_empty()
                    && n.len() <= 9
                    && n.bytes().all(|b| b.is_ascii_digit())
                    && (n.len() == 1 || !n.starts_with('0'))
            })
            && is_digest(&self.sha256)
            && (1..=64).contains(&self.license.len())
            && self
                .license
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'+'))
    }
}
#[derive(Serialize)]
pub struct ModuleEvidence {
    id: String,
    relative_path: String,
    source_sha256: String,
}
#[derive(Serialize)]
pub struct GraphPlan {
    version: &'static str,
    graph_sha256: String,
    entry_module: String,
    module_evidence: Vec<ModuleEvidence>,
    dependency_order: Option<Vec<String>>,
    matched_allowlist: Vec<Dependency>,
    unmatched_dependencies: Vec<Dependency>,
    unresolved_imports: Vec<String>,
    blockers: Vec<&'static str>,
    authority: &'static str,
    qualification: &'static str,
}
#[derive(Serialize)]
struct ImportEdge {
    importer: String,
    imported: String,
}

/// Separate opt-in envelope; the default v1 plan remains unchanged.
#[derive(Serialize)]
pub struct GraphEdgesInspection {
    version: &'static str,
    kind: &'static str,
    authority: &'static str,
    plan: GraphPlan,
    import_edges: Vec<ImportEdge>,
}

pub fn graph_plan(path: &Path) -> Result<GraphPlan, ContractError> {
    graph_plan_inner(path).map(|(plan, _)| plan)
}

pub fn graph_edges_inspection(path: &Path) -> Result<GraphEdgesInspection, ContractError> {
    let (plan, import_edges) = graph_plan_inner(path)?;
    Ok(GraphEdgesInspection {
        version: "1",
        kind: "graph_edges_inspection",
        authority: "none",
        plan,
        import_edges,
    })
}

fn graph_plan_inner(path: &Path) -> Result<(GraphPlan, Vec<ImportEdge>), ContractError> {
    let bytes = read_regular_file(path, MAX_BYTES)?;
    if bytes.len() > MAX_BYTES {
        return Err(ContractError::Invalid("graph exceeds 64 KiB"));
    }
    let g: Graph = serde_json::from_slice(&bytes)?;
    if g.version != "1"
        || !key(&g.entry_module)
        || !(1..=64).contains(&g.modules.len())
        || g.dependencies.len() > 32
        || g.allowlist.len() > 32
        || g.unresolved_imports.len() > 64
    {
        return Err(ContractError::Invalid("invalid graph version or size"));
    }
    let mut ids = BTreeMap::new();
    let mut paths = BTreeSet::new();
    for m in &g.modules {
        if !key(&m.id)
            || !path_label(&m.relative_path)
            || !is_digest(&m.source_sha256)
            || m.imports.len() > 64
            || ids.insert(m.id.clone(), m).is_some()
            || !paths.insert(m.relative_path.as_str())
        {
            return Err(ContractError::Invalid(
                "invalid or duplicate module identity/path",
            ));
        }
    }
    if !ids.contains_key(&g.entry_module) {
        return Err(ContractError::Invalid("entry module missing"));
    }
    let mut remaining = BTreeMap::new();
    for m in &g.modules {
        let set: BTreeSet<_> = m.imports.iter().cloned().collect();
        if set.len() != m.imports.len() || set.iter().any(|name| !ids.contains_key(name)) {
            return Err(ContractError::Invalid(
                "module references must be unique declared identities",
            ));
        }
        remaining.insert(m.id.clone(), set);
    }
    // BTreeMap and BTreeSet make output deterministic even for cyclic graphs.
    let import_edges = remaining
        .iter()
        .flat_map(|(importer, targets)| {
            targets.iter().map(move |imported| ImportEdge {
                importer: importer.clone(),
                imported: imported.clone(),
            })
        })
        .collect();
    let mut order = Vec::new();
    while !remaining.is_empty() {
        let Some(next) = remaining
            .iter()
            .find(|(_, deps)| deps.is_empty())
            .map(|(id, _)| id.clone())
        else {
            break;
        };
        remaining.remove(&next);
        for deps in remaining.values_mut() {
            deps.remove(&next);
        }
        order.push(next);
    }
    let dependency_order = remaining.is_empty().then_some(order);
    let mut seen = BTreeSet::new();
    if g.dependencies
        .iter()
        .any(|d| !d.valid() || !seen.insert(d.name.as_str()))
    {
        return Err(ContractError::Invalid(
            "invalid or duplicate locked dependency",
        ));
    }
    seen.clear();
    if g.allowlist
        .iter()
        .any(|d| !d.valid() || !seen.insert(d.name.as_str()))
    {
        return Err(ContractError::Invalid(
            "invalid or duplicate allowlist entry",
        ));
    }
    seen.clear();
    if g.unresolved_imports
        .iter()
        .any(|s| !key(s) || !seen.insert(s.as_str()))
    {
        return Err(ContractError::Invalid(
            "invalid or duplicate unresolved import identity",
        ));
    }
    let (mut matched_allowlist, mut unmatched_dependencies): (Vec<_>, Vec<_>) = g
        .dependencies
        .into_iter()
        .partition(|d| g.allowlist.contains(d));
    matched_allowlist.sort_by(|a, b| a.name.cmp(&b.name));
    unmatched_dependencies.sort_by(|a, b| a.name.cmp(&b.name));
    let mut blockers = Vec::new();
    if dependency_order.is_none() {
        blockers.push("cyclic_module_graph");
    }
    if !unmatched_dependencies.is_empty() {
        blockers.push("dependency_not_exact_allowlist_match");
    }
    if !g.unresolved_imports.is_empty() {
        blockers.push("unresolved_imports");
    }
    blockers.extend([
        "source_bundle_and_dependency_provenance_unverified",
        "human_and_consumer_review_required",
    ]);
    let module_evidence = ids
        .values()
        .map(|m| ModuleEvidence {
            id: m.id.clone(),
            relative_path: m.relative_path.clone(),
            source_sha256: m.source_sha256.clone(),
        })
        .collect();
    Ok((
        GraphPlan {
            version: "1",
            graph_sha256: sha256(&bytes),
            entry_module: g.entry_module,
            module_evidence,
            dependency_order,
            matched_allowlist,
            unmatched_dependencies,
            unresolved_imports: g.unresolved_imports,
            blockers,
            authority: "none",
            qualification: "Deterministic logical graph and exact caller-supplied dependency matches only. No source bundle read, package lookup, resolution, installation, approval, substitution, assembly or execution. Cycles and unsupported imports remain limitations.",
        },
        import_edges,
    ))
}

#[derive(Serialize)]
pub struct AdapterCapability {
    id: &'static str,
    status: &'static str,
    scope: &'static str,
}
pub fn adapter_registry() -> Vec<AdapterCapability> {
    vec![
        AdapterCapability {
            id: "python_cli",
            status: "narrow_preview",
            scope: "Single-source string worker preview and exact explicitly approved native greeting fixture. No broad Python claim.",
        },
        AdapterCapability {
            id: "python_multi_file",
            status: "fixture_assembly_only",
            scope: "Approved bounded source bundles, graph lock planning and exact two-module greeting source assembly; no general adapter or execution.",
        },
        AdapterCapability {
            id: "node_js",
            status: "unsupported",
            scope: "No validated async adapter.",
        },
        AdapterCapability {
            id: "desktop_ui",
            status: "unsupported",
            scope: "No approved native widget/state adapter.",
        },
        AdapterCapability {
            id: "runtime_observation",
            status: "unsupported",
            scope: "No authorized process capture adapter.",
        },
        AdapterCapability {
            id: "binary_hybrid",
            status: "unsupported",
            scope: "No scoped authorized binary/hybrid integration.",
        },
        AdapterCapability {
            id: "java_csharp",
            status: "unsupported",
            scope: "No verified managed-language type/interop adapter.",
        },
        AdapterCapability {
            id: "c_cpp",
            status: "unsupported",
            scope: "No verified incremental FFI/ownership adapter.",
        },
        AdapterCapability {
            id: "hardware",
            status: "unsupported",
            scope: "No documented validated read-only device adapter; no driver or firmware changes.",
        },
    ]
}

impl GraphPlan {
    pub(crate) fn ensure_bundle(
        &mut self,
        bundle: &crate::store::BundleReceipt,
    ) -> std::io::Result<()> {
        let entry_matches = self
            .module_evidence
            .iter()
            .any(|m| m.id == self.entry_module && m.relative_path == bundle.entry);
        if !entry_matches
            || self.module_evidence.len() != bundle.files.len()
            || self.module_evidence.iter().any(|m| {
                !bundle
                    .files
                    .iter()
                    .any(|f| f.path == m.relative_path && f.sha256 == m.source_sha256)
            })
        {
            return Err(crate::project::invalid(
                "graph path/hash or entry differs from the verified source bundle",
            ));
        }
        self.blockers
            .retain(|b| *b != "source_bundle_and_dependency_provenance_unverified");
        self.blockers.push("dependency_provenance_unverified");
        self.qualification = "Copied source bundle path/hash/entry checked; logical graph and exact supplied lock matches only. Import semantics and dependency provenance are not attested; no approval or execution.";
        Ok(())
    }
}
