//! Bounded, caller-supplied whole-tree resource evidence. No process observation.
use super::{JobStore, directory, exists, read_file, write_new};
use crate::project::{Project, invalid, is_digest, sha256};
use serde::{Deserialize, Serialize};
use std::{collections::HashSet, fs, io, path::Path};

const MAX_BYTES: usize = 256 * 1024;
const MAX_RECORDS: usize = 32;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    elapsed_ms: u64,
    private_bytes: u64,
    working_set_bytes: u64,
    cpu_ms: u64,
    process_count: u32,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Run {
    run_id: String,
    startup_ms: u64,
    footprint_bytes: u64,
    samples: Vec<Sample>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    mode: Mode,
    original: Run,
    candidate: Run,
}
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Mode {
    Warm,
    Cold,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    version: String,
    job_id: String,
    revision: u64,
    source_sha256: String,
    rust_sha256: String,
    stdout_sha256: String,
    whole_process_tree: bool,
    workload_sha256: String,
    environment_sha256: String,
    toolchain_id: String,
    hardware: String,
    os: String,
    power_mode: String,
    workload: String,
    sampler_version: String,
    pairs: Vec<Pair>,
}

#[derive(Debug, Serialize)]
struct Summary {
    count: usize,
    min: u64,
    median: f64,
    max: u64,
}
fn summary(mut v: Vec<u64>) -> Summary {
    v.sort_unstable();
    let n = v.len();
    let median = if n.is_multiple_of(2) {
        (v[n / 2 - 1] as f64 + v[n / 2] as f64) / 2.0
    } else {
        v[n / 2] as f64
    };
    Summary {
        count: n,
        min: v[0],
        median,
        max: v[n - 1],
    }
}

#[derive(Debug, Serialize)]
struct Implementation {
    run_ids: Vec<String>,
    startup_ms: Summary,
    footprint_bytes: Summary,
    initial_private_bytes: Summary,
    peak_private_bytes: Summary,
    initial_working_set_bytes: Summary,
    peak_working_set_bytes: Summary,
    cpu_ms: Summary,
    peak_process_count: Summary,
}
#[derive(Debug, Serialize)]
struct ModeSummary {
    mode: Mode,
    original: Implementation,
    candidate: Implementation,
}
#[derive(Debug, Serialize)]
pub struct ResourceReport {
    version: &'static str,
    job_id: String,
    revision: u64,
    evidence_sha256: String,
    source_sha256: String,
    rust_sha256: String,
    verified_stdout_sha256: String,
    workload_sha256: String,
    environment_sha256: String,
    toolchain_id: String,
    hardware: String,
    os: String,
    power_mode: String,
    workload: String,
    sampler_version: String,
    modes: Vec<ModeSummary>,
    qualification: &'static str,
}
fn label(s: &str) -> bool {
    !s.trim().is_empty() && s.chars().count() <= 128 && !s.chars().any(char::is_control)
}
fn id(s: &str) -> bool {
    s.len() == 32
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
impl Run {
    fn validate(&self, ids: &mut HashSet<String>) -> io::Result<()> {
        if !id(&self.run_id)
            || !ids.insert(self.run_id.clone())
            || self.startup_ms == 0
            || self.startup_ms > 3_600_000
            || self.footprint_bytes == 0
            || self.footprint_bytes > (1_u64 << 50)
            || !(2..=128).contains(&self.samples.len())
            || self.samples[0].elapsed_ms != 0
            || self.samples[0].cpu_ms != 0
            || self.samples.last().unwrap().elapsed_ms < self.startup_ms
            || self.samples.iter().any(|s| {
                s.elapsed_ms > 3_600_000
                    || s.private_bytes > (1_u64 << 50)
                    || s.working_set_bytes > (1_u64 << 50)
                    || s.cpu_ms > 3_600_000 * 4096
                    || !(1..=4096).contains(&s.process_count)
            })
            || self.samples.windows(2).any(|pair| {
                pair[0].elapsed_ms >= pair[1].elapsed_ms || pair[0].cpu_ms > pair[1].cpu_ms
            })
        {
            return Err(invalid(
                "invalid resource run identity, sample order, dimensions or units",
            ));
        }
        Ok(())
    }
}
fn summarize(runs: &[&Run]) -> Implementation {
    let each = |f: fn(&Run) -> u64| summary(runs.iter().map(|r| f(r)).collect());
    Implementation {
        run_ids: runs.iter().map(|r| r.run_id.clone()).collect(),
        startup_ms: each(|r| r.startup_ms),
        footprint_bytes: each(|r| r.footprint_bytes),
        initial_private_bytes: each(|r| r.samples[0].private_bytes),
        peak_private_bytes: each(|r| r.samples.iter().map(|s| s.private_bytes).max().unwrap()),
        initial_working_set_bytes: each(|r| r.samples[0].working_set_bytes),
        peak_working_set_bytes: each(|r| {
            r.samples.iter().map(|s| s.working_set_bytes).max().unwrap()
        }),
        cpu_ms: each(|r| r.samples.last().unwrap().cpu_ms),
        peak_process_count: each(|r| {
            r.samples
                .iter()
                .map(|s| u64::from(s.process_count))
                .max()
                .unwrap()
        }),
    }
}
fn report(project: &Project, bytes: &[u8]) -> io::Result<ResourceReport> {
    let verified = project
        .verification
        .as_ref()
        .ok_or_else(|| invalid("job has no committed verification"))?;
    if project.active_action.is_some() {
        return Err(invalid("job has an unfinished action"));
    }
    let raw: Raw = serde_json::from_slice(bytes).map_err(invalid)?;
    if raw.version != "1"
        || raw.job_id != project.id
        || raw.revision != project.revision
        || raw.source_sha256 != verified.source_sha256
        || raw.rust_sha256 != verified.rust_sha256
        || raw.stdout_sha256 != verified.stdout_sha256
        || !raw.whole_process_tree
        || !is_digest(&raw.workload_sha256)
        || !is_digest(&raw.environment_sha256)
        || ![
            &raw.hardware,
            &raw.os,
            &raw.power_mode,
            &raw.workload,
            &raw.sampler_version,
            &raw.toolchain_id,
        ]
        .into_iter()
        .all(|s| label(s))
        || !(6..=40).contains(&raw.pairs.len())
    {
        return Err(invalid(
            "resource evidence identity, context, scope or trial count does not match",
        ));
    }
    let mut ids = HashSet::new();
    for pair in &raw.pairs {
        pair.original.validate(&mut ids)?;
        pair.candidate.validate(&mut ids)?;
    }
    let mut modes = Vec::new();
    for mode in [Mode::Warm, Mode::Cold] {
        let pairs = raw
            .pairs
            .iter()
            .filter(|p| p.mode == mode)
            .collect::<Vec<_>>();
        if !(3..=20).contains(&pairs.len()) {
            return Err(invalid("expected 3-20 paired warm and cold trials each"));
        }
        modes.push(ModeSummary {
            mode,
            original: summarize(&pairs.iter().map(|p| &p.original).collect::<Vec<_>>()),
            candidate: summarize(&pairs.iter().map(|p| &p.candidate).collect::<Vec<_>>()),
        });
    }
    Ok(ResourceReport {
        version: "1",
        job_id: project.id.clone(),
        revision: project.revision,
        evidence_sha256: sha256(bytes),
        source_sha256: raw.source_sha256,
        rust_sha256: raw.rust_sha256,
        verified_stdout_sha256: raw.stdout_sha256,
        workload_sha256: raw.workload_sha256,
        environment_sha256: raw.environment_sha256,
        toolchain_id: raw.toolchain_id,
        hardware: raw.hardware,
        os: raw.os,
        power_mode: raw.power_mode,
        workload: raw.workload,
        sampler_version: raw.sampler_version,
        modes,
        qualification: "Supplied whole-tree labels and samples only. Peak values are sampled maxima, not guaranteed continuous peaks; warm/cold and provenance are unverified. No capture, performance superiority, or approval claim.",
    })
}

impl JobStore {
    pub fn resource_report(&self, path: &Path) -> io::Result<ResourceReport> {
        let project = self.project()?;
        let bytes = read_file(path, MAX_BYTES)?;
        let result = report(&project, &bytes)?;
        if self.project()? != project || read_file(path, MAX_BYTES)? != bytes {
            return Err(invalid(
                "resource evidence or job changed during inspection",
            ));
        }
        Ok(result)
    }

    /// Store exactly the reviewed raw evidence under a content digest using
    /// the existing writer lock and publish-once hard link. Never runs a sampler.
    pub fn record_resource(
        &self,
        path: &Path,
        approved: bool,
        revision: u64,
        digest: &str,
    ) -> io::Result<ResourceReport> {
        if !approved || !is_digest(digest) {
            return Err(invalid("explicit review and evidence digest required"));
        }
        let _writer = self.writer()?;
        let project = self.project()?;
        let bytes = read_file(path, MAX_BYTES)?;
        if project.revision != revision || sha256(&bytes) != digest {
            return Err(invalid(
                "resource approval differs from current job/evidence",
            ));
        }
        let result = report(&project, &bytes)?;
        if self.project()? != project || read_file(path, MAX_BYTES)? != bytes {
            return Err(invalid("resource evidence or job changed during recording"));
        }
        let root = self.project.join(".soulforge/metrics");
        if !exists(&root)? {
            fs::create_dir(&root)?;
        }
        directory(&root)?;
        let final_path = root.join(format!("resource-{digest}.json"));
        if exists(&final_path)? {
            if read_file(&final_path, MAX_BYTES)? == bytes {
                return Ok(result);
            }
            return Err(invalid("existing resource evidence differs"));
        }
        let mut count = 0;
        for item in fs::read_dir(&root)? {
            item?;
            count += 1;
            if count >= MAX_RECORDS {
                return Err(invalid(
                    "resource retention limit reached; manual review required",
                ));
            }
        }
        let temporary = root.join(format!(
            ".pending-{}-{}",
            std::process::id(),
            super::timestamp_ms()?
        ));
        write_new(&temporary, &bytes)?;
        let link = fs::hard_link(&temporary, &final_path);
        let _ = fs::remove_file(temporary);
        link?;
        Ok(result)
    }
    pub fn recorded_resource(&self, digest: &str) -> io::Result<ResourceReport> {
        if !is_digest(digest) {
            return Err(invalid("invalid resource evidence digest"));
        }
        let root = self.project.join(".soulforge/metrics");
        directory(&root)?;
        let path = root.join(format!("resource-{digest}.json"));
        let project = self.project()?;
        let bytes = read_file(&path, MAX_BYTES)?;
        if sha256(&bytes) != digest {
            return Err(invalid("recorded resource bytes changed"));
        }
        let result = report(&project, &bytes)?;
        if self.project()? != project || read_file(&path, MAX_BYTES)? != bytes {
            return Err(invalid("recorded evidence or job changed"));
        }
        Ok(result)
    }
}

#[derive(Debug, Serialize)]
struct PairedDelta {
    count: usize,
    candidate_lower: usize,
    equal: usize,
    candidate_higher: usize,
    min: i64,
    median: f64,
    max: i64,
}
fn paired_delta(pairs: &[&Pair], metric: fn(&Run) -> u64) -> PairedDelta {
    // All resource dimensions are bounded by v1 validation, well within i64.
    let mut values: Vec<i64> = pairs
        .iter()
        .map(|p| metric(&p.candidate) as i64 - metric(&p.original) as i64)
        .collect();
    values.sort_unstable();
    let n = values.len();
    let median = if n.is_multiple_of(2) {
        (values[n / 2 - 1] as f64 + values[n / 2] as f64) / 2.0
    } else {
        values[n / 2] as f64
    };
    PairedDelta {
        count: n,
        candidate_lower: values.iter().filter(|&&v| v < 0).count(),
        equal: values.iter().filter(|&&v| v == 0).count(),
        candidate_higher: values.iter().filter(|&&v| v > 0).count(),
        min: values[0],
        median,
        max: values[n - 1],
    }
}
#[derive(Debug, Serialize)]
struct PairedMode {
    mode: Mode,
    original_candidate_run_ids: Vec<[String; 2]>,
    startup_ms: PairedDelta,
    footprint_bytes: PairedDelta,
    peak_private_bytes: PairedDelta,
    peak_working_set_bytes: PairedDelta,
    sampled_cpu_ms: PairedDelta,
    peak_process_count: PairedDelta,
}
#[derive(Debug, Serialize)]
pub struct ResourcePairComparison {
    version: &'static str,
    kind: &'static str,
    authority: &'static str,
    job_id: String,
    revision: u64,
    evidence_sha256: String,
    source_sha256: String,
    rust_sha256: String,
    stdout_sha256: String,
    workload_sha256: String,
    environment_sha256: String,
    modes: Vec<PairedMode>,
    qualification: &'static str,
}
impl JobStore {
    /// Compare existing validated v1 pairs, preserving paired signed differences.
    /// Does not change the v1 resource report, run programs or attest provenance.
    pub fn resource_pair_comparison(&self, path: &Path) -> io::Result<ResourcePairComparison> {
        let project = self.project()?;
        let bytes = read_file(path, MAX_BYTES)?;
        let checked = report(&project, &bytes)?;
        let raw: Raw = serde_json::from_slice(&bytes).map_err(invalid)?;
        let mut modes = Vec::new();
        for mode in [Mode::Warm, Mode::Cold] {
            let pairs = raw
                .pairs
                .iter()
                .filter(|p| p.mode == mode)
                .collect::<Vec<_>>();
            let delta = |metric: fn(&Run) -> u64| paired_delta(&pairs, metric);
            modes.push(PairedMode {
                mode,
                original_candidate_run_ids: pairs
                    .iter()
                    .map(|p| [p.original.run_id.clone(), p.candidate.run_id.clone()])
                    .collect(),
                startup_ms: delta(|r| r.startup_ms),
                footprint_bytes: delta(|r| r.footprint_bytes),
                peak_private_bytes: delta(|r| {
                    r.samples.iter().map(|s| s.private_bytes).max().unwrap()
                }),
                peak_working_set_bytes: delta(|r| {
                    r.samples.iter().map(|s| s.working_set_bytes).max().unwrap()
                }),
                sampled_cpu_ms: delta(|r| r.samples.last().unwrap().cpu_ms),
                peak_process_count: delta(|r| {
                    r.samples
                        .iter()
                        .map(|s| u64::from(s.process_count))
                        .max()
                        .unwrap()
                }),
            });
        }
        if self.project()? != project || read_file(path, MAX_BYTES)? != bytes {
            return Err(invalid(
                "resource evidence or job changed during comparison",
            ));
        }
        Ok(ResourcePairComparison {
            version: "1",
            kind: "resource_pair_comparison",
            authority: "none",
            job_id: project.id,
            revision: project.revision,
            evidence_sha256: checked.evidence_sha256,
            source_sha256: raw.source_sha256,
            rust_sha256: raw.rust_sha256,
            stdout_sha256: raw.stdout_sha256,
            environment_sha256: raw.environment_sha256,
            workload_sha256: raw.workload_sha256,
            modes,
            qualification: "Signed candidate-minus-original differences from supplied paired v1 samples; modes kept separate. Sampled peaks and CPU are not continuous measurements. Pairing, context and provenance are not attested; no significance, optimization or release claim.",
        })
    }
}
