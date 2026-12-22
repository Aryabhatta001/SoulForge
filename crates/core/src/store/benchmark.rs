//! Read-only timing evidence linked to an already verified job.
use super::{JobStore, read_file};
use crate::project::{invalid, is_digest, sha256};
use serde::{Deserialize, Serialize};
use std::{io, path::Path};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    recorded_utc: String,
    fixture_sha256: FixtureHashes,
    docker_server: String,
    measurements: Measurements,
    qualification: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FixtureHashes {
    python: String,
    rust: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Measurements {
    python: Samples,
    rust: Samples,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Samples {
    tag: String,
    image_id: String,
    empty: Vec<Empty>,
    workload: Vec<Workload>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Empty {
    container_total_ms: f64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workload {
    container_total_ms: f64,
    exec_wall_ms: Vec<f64>,
    compile_wall_ms: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct TimingSummary {
    pub count: usize,
    pub min_ms: f64,
    pub median_ms: f64,
    pub max_ms: f64,
}
fn summarize(mut values: Vec<f64>) -> io::Result<TimingSummary> {
    if values.is_empty()
        || values
            .iter()
            .any(|x| !x.is_finite() || *x <= 0.0 || *x > 3_600_000.0)
    {
        return Err(invalid(
            "benchmark durations must be positive finite milliseconds within one hour",
        ));
    }
    values.sort_by(f64::total_cmp);
    let count = values.len();
    let median_ms = if count.is_multiple_of(2) {
        (values[count / 2 - 1] + values[count / 2]) / 2.0
    } else {
        values[count / 2]
    };
    Ok(TimingSummary {
        count,
        min_ms: values[0],
        median_ms,
        max_ms: values[count - 1],
    })
}

#[derive(Debug, Serialize)]
pub struct ImplementationTiming {
    pub image_id: String,
    pub tag: String,
    pub empty_container: TimingSummary,
    pub workload_container: TimingSummary,
    pub first_command: TimingSummary,
    pub subsequent_commands: TimingSummary,
    pub compilation: Option<TimingSummary>,
}
impl Samples {
    fn dimensions(&self) -> io::Result<(usize, usize)> {
        let n = self.workload.len();
        let per = self.workload.first().map_or(0, |x| x.exec_wall_ms.len());
        if !(3..=32).contains(&n)
            || self.empty.len() != n
            || !(2..=32).contains(&per)
            || self.workload.iter().any(|x| x.exec_wall_ms.len() != per)
        {
            return Err(invalid(
                "expected balanced 3–32 trials each with 2–32 commands",
            ));
        }
        Ok((n, per))
    }
    fn summary(self, tag: &str, compiling: bool) -> io::Result<ImplementationTiming> {
        if self.tag != tag
            || !self.image_id.strip_prefix("sha256:").is_some_and(is_digest)
            || self
                .workload
                .iter()
                .any(|x| x.compile_wall_ms.is_some() != compiling)
        {
            return Err(invalid(
                "benchmark image or compile phase differs from expected workload",
            ));
        }
        Ok(ImplementationTiming {
            image_id: self.image_id,
            tag: self.tag,
            empty_container: summarize(self.empty.iter().map(|x| x.container_total_ms).collect())?,
            workload_container: summarize(
                self.workload.iter().map(|x| x.container_total_ms).collect(),
            )?,
            first_command: summarize(self.workload.iter().map(|x| x.exec_wall_ms[0]).collect())?,
            subsequent_commands: summarize(
                self.workload
                    .iter()
                    .flat_map(|x| x.exec_wall_ms.iter().skip(1).copied())
                    .collect(),
            )?,
            compilation: if compiling {
                Some(summarize(
                    self.workload
                        .iter()
                        .filter_map(|x| x.compile_wall_ms)
                        .collect(),
                )?)
            } else {
                None
            },
        })
    }
}

#[derive(Debug, Serialize)]
pub struct BenchmarkReport {
    pub version: &'static str,
    pub job_id: String,
    pub revision: u64,
    pub source_sha256: String,
    pub rust_sha256: String,
    pub verified_stdout_sha256: String,
    pub evidence_sha256: String,
    pub python: ImplementationTiming,
    pub rust: ImplementationTiming,
    pub qualification: &'static str,
}

impl JobStore {
    /// Validate and summarize user-supplied timing evidence without executing
    /// anything or promoting a job. Digest matching is not measurement attestation.
    pub fn benchmark_report(&self, path: &Path) -> io::Result<BenchmarkReport> {
        let project = self.project()?;
        let verified = project
            .verification
            .ok_or_else(|| invalid("job has no committed verification"))?;
        if project.active_action.is_some() {
            return Err(invalid("job has an unfinished action"));
        }
        let bytes = read_file(path, 256 * 1024)?;
        let raw: Raw = serde_json::from_slice(&bytes).map_err(invalid)?;
        if raw.fixture_sha256.python != verified.source_sha256
            || raw.fixture_sha256.rust != verified.rust_sha256
        {
            return Err(invalid(
                "benchmark fixture hashes differ from committed verification",
            ));
        }
        if raw.recorded_utc.is_empty()
            || raw.recorded_utc.len() > 64
            || !raw.docker_server.starts_with("linux ")
            || raw.docker_server.len() > 80
            || raw.qualification.is_empty()
            || raw.qualification.len() > 512
            || raw.measurements.python.dimensions()? != raw.measurements.rust.dimensions()?
        {
            return Err(invalid(
                "benchmark metadata or balanced trial counts are inconsistent",
            ));
        }
        Ok(BenchmarkReport {
            version: "1",
            job_id: project.id,
            revision: project.revision,
            source_sha256: verified.source_sha256,
            rust_sha256: verified.rust_sha256,
            verified_stdout_sha256: verified.stdout_sha256,
            evidence_sha256: sha256(&bytes),
            python: raw
                .measurements
                .python
                .summary(&verified.images[0], false)?,
            rust: raw.measurements.rust.summary(&verified.images[1], true)?,
            qualification: "Reported wall-clock measurements only; digest matching is not attestation of trial execution or image provenance. No RAM, cold-cache, speed superiority, or release approval claim.",
        })
    }
}
