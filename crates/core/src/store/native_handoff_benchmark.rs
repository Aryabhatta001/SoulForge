//! Read-only validation of the exact calibrated greeting measurement receipt.
//! This is consistency checking, not attestation of measurements.
use crate::project::{invalid, is_digest, sha256};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, io};

const LIMIT: usize = 128 * 1024;
const LAUNCHER_SOURCE: &str = "51f066e2b0e3eb3b4ddd9b255d6bdc039cd312e521a45f68983715db262e1a47";
const LAUNCHER: &str = "e56834240e7cb540e9ec7c54f1fb1d33a6d8badd65f490e595199ca0fc60cbe4";
const SCRIPT: &str = "7fbde26809524c1636d4b30bca80a066c8a3e6d3bbd6364079517a45057e822b";
const SCOPE: &str = "20 alternating fresh-process starts in the same pinned Linux container; OS file caches not flushed; calibrated per-child wait4 RSS is a peak resident-set observation, not private bytes, tree memory or general benchmark.";
pub(super) const REPORT_LIMIT: usize = LIMIT;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CalibrationSample {
    elapsed_ns: u64,
    peak_child_rss_kib: u64,
    exit: u32,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Calibration {
    small: CalibrationSample,
    #[serde(rename = "32_mib_touched")]
    large: CalibrationSample,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sample {
    elapsed_ns: u64,
    peak_child_rss_kib: u64,
    exit: u32,
    stdout_sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    pair: usize,
    order: [String; 2],
    python: Sample,
    rust: Sample,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sandbox {
    label: String,
    container_id: String,
    image: String,
    entrypoint: String,
    command_sha256: String,
    network: String,
    root_read_only: bool,
    user: String,
    pids: u32,
    memory_bytes: u64,
    nano_cpus: u64,
    cap_drop: Vec<String>,
    no_new_privileges: bool,
    mounts: Vec<serde_json::Value>,
    tmpfs: BTreeMap<String, String>,
    exit_code: u32,
    removed_absent: bool,
}
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Median {
    elapsed_ns: f64,
    peak_child_rss_kib: f64,
}
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Medians {
    python: Median,
    rust: Median,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Raw {
    clock: String,
    memory: String,
    calibration: Calibration,
    pairs: Vec<Pair>,
    source_sha256: String,
    artifact_sha256: String,
    artifact_bytes: usize,
    launcher_source_sha256: String,
    launcher_sha256: String,
    launcher_bytes: usize,
    build_script_sha256: String,
    sandbox_observations: [Sandbox; 2],
    scope: String,
    medians: Medians,
    memory_resolution_nonzero: bool,
}

#[derive(Debug, Serialize)]
pub(super) struct BenchmarkSummary {
    report_sha256: String,
    pairs: usize,
    calibration_small_kib: u64,
    calibration_touched_kib: u64,
    medians: Medians,
    qualification: &'static str,
}
fn duration_ok(value: u64) -> bool {
    (1..10_000_000_000).contains(&value)
}
fn sample_ok(s: &Sample, output: &str) -> bool {
    duration_ok(s.elapsed_ns)
        && (1..=262144).contains(&s.peak_child_rss_kib)
        && s.exit == 0
        && s.stdout_sha256 == output
}
fn sandbox_ok(s: &Sandbox, build: bool) -> bool {
    let (label, image, entrypoint, command, memory) = if build {
        (
            "build",
            "sha256:7fa728f3678acf5980d5db70960cf8491aff9411976789086676bdf0c19db39e",
            "/bin/sh",
            "e99d3f9bcbda4e6170a951b953b13c7707b6ae55e432cb53089c087e492af9bb",
            805306368,
        )
    } else {
        (
            "benchmark",
            "sha256:608ead88b4be5e5f73e861b3fc7cc07076c9565a907051140a252e4d7be36534",
            "/usr/local/bin/python",
            "ff55e1e6ce0136ddb95cfae2d2e189e43ab9e6757579e7b0c397245c9c581772",
            268435456,
        )
    };
    s.label == label
        && s.image == image
        && s.entrypoint == entrypoint
        && s.command_sha256 == command
        && is_digest(&s.container_id)
        && s.network == "none"
        && s.root_read_only
        && s.user == "65534:65534"
        && s.pids == 64
        && s.memory_bytes == memory
        && s.nano_cpus == 1000000000
        && s.cap_drop == ["ALL"]
        && s.no_new_privileges
        && s.mounts.is_empty()
        && s.tmpfs.len() == 1
        && s.tmpfs
            .get("/tmp")
            .is_some_and(|v| v == "rw,exec,nosuid,nodev,size=128m")
        && s.exit_code == 0
        && s.removed_absent
}
fn median(mut values: Vec<u64>) -> f64 {
    values.sort_unstable();
    (values[9] + values[10]) as f64 / 2.0
}
fn summarize(samples: impl Iterator<Item = Sample>) -> Median {
    let (time, rss): (Vec<_>, Vec<_>) = samples
        .map(|s| (s.elapsed_ns, s.peak_child_rss_kib))
        .unzip();
    Median {
        elapsed_ns: median(time),
        peak_child_rss_kib: median(rss),
    }
}

pub(super) fn validate(
    bytes: &[u8],
    source: &str,
    artifact: &str,
    artifact_bytes: usize,
    output: &str,
) -> io::Result<BenchmarkSummary> {
    if bytes.len() > LIMIT {
        return Err(invalid("native benchmark report exceeds limit"));
    }
    let raw: Raw = serde_json::from_slice(bytes).map_err(invalid)?;
    let small = &raw.calibration.small;
    let large = &raw.calibration.large;
    if raw.clock != "CLOCK_MONOTONIC"
        || raw.memory != "Linux wait4 ru_maxrss KiB per child of small C launcher"
        || raw.scope != SCOPE
        || raw.source_sha256 != source
        || raw.artifact_sha256 != artifact
        || raw.artifact_bytes != artifact_bytes
        || raw.launcher_source_sha256 != LAUNCHER_SOURCE
        || raw.launcher_sha256 != LAUNCHER
        || raw.launcher_bytes != 779376
        || raw.build_script_sha256 != SCRIPT
        || !raw.memory_resolution_nonzero
        || raw.pairs.len() != 20
        || small.exit != 0
        || large.exit != 0
        || !duration_ok(small.elapsed_ns)
        || !duration_ok(large.elapsed_ns)
        || small.peak_child_rss_kib > 4096
        || large.peak_child_rss_kib > 262144
        || large
            .peak_child_rss_kib
            .saturating_sub(small.peak_child_rss_kib)
            < 24576
        || !sandbox_ok(&raw.sandbox_observations[0], true)
        || !sandbox_ok(&raw.sandbox_observations[1], false)
        || raw.sandbox_observations[0].container_id == raw.sandbox_observations[1].container_id
    {
        return Err(invalid(
            "native benchmark identity, calibration or sandbox evidence differs",
        ));
    }
    for (index, pair) in raw.pairs.iter().enumerate() {
        let order = if index % 2 == 0 {
            ["python", "rust"]
        } else {
            ["rust", "python"]
        };
        if pair.pair != index + 1
            || pair.order != order
            || !sample_ok(&pair.python, output)
            || !sample_ok(&pair.rust, output)
        {
            return Err(invalid(
                "native benchmark pairs are incomplete or differ from reviewed output",
            ));
        }
    }
    let (python, rust): (Vec<_>, Vec<_>) =
        raw.pairs.into_iter().map(|p| (p.python, p.rust)).unzip();
    let medians = Medians {
        python: summarize(python.into_iter()),
        rust: summarize(rust.into_iter()),
    };
    if medians != raw.medians {
        return Err(invalid(
            "native benchmark medians differ from raw observations",
        ));
    }
    Ok(BenchmarkSummary {
        report_sha256: sha256(bytes),
        pairs: 20,
        calibration_small_kib: small.peak_child_rss_kib,
        calibration_touched_kib: large.peak_child_rss_kib,
        medians,
        qualification: "Reported calibrated exact greeting observations only; digest/structure checking is not measurement attestation. Fresh process startup, not OS cold-cache; no private bytes, whole process tree or release authority.",
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const SOURCE: &str = "03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5";
    const ARTIFACT: &str = "33a9c1084c878fa94b863431bb3eb348c0f5079dc093ce44b9430f7f129384dc";
    const OUTPUT: &str = "a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9";
    const DATA: &[u8] = include_bytes!("../../../../docs/native-greeting-memory-2026-12-27.json");
    #[test]
    fn calibrated_report_binds_exact_fixture_and_recomputes_medians() {
        let report = validate(DATA, SOURCE, ARTIFACT, 3939048, OUTPUT).unwrap();
        assert_eq!(report.medians.python.peak_child_rss_kib, 9056.0);
        assert_eq!(report.medians.rust.peak_child_rss_kib, 1996.0);
        assert_eq!(report.medians.python.elapsed_ns, 11957160.5);
        assert_eq!(report.medians.rust.elapsed_ns, 907309.5);
        assert!(validate(DATA, ARTIFACT, ARTIFACT, 3939048, OUTPUT).is_err());
        assert!(validate(DATA, SOURCE, ARTIFACT, 1, OUTPUT).is_err());
    }
    #[test]
    fn calibrated_report_rejects_inconsistent_raw_evidence() {
        let original: serde_json::Value = serde_json::from_slice(DATA).unwrap();
        for (pointer, value) in [
            ("/pairs/0/python/stdout_sha256", serde_json::json!(ARTIFACT)),
            ("/pairs/0/python/peak_child_rss_kib", serde_json::json!(0)),
            ("/pairs/0/order/0", serde_json::json!("rust")),
            (
                "/calibration/32_mib_touched/peak_child_rss_kib",
                serde_json::json!(100),
            ),
            ("/medians/rust/elapsed_ns", serde_json::json!(1)),
            (
                "/sandbox_observations/1/removed_absent",
                serde_json::json!(false),
            ),
            (
                "/sandbox_observations/1/network",
                serde_json::json!("bridge"),
            ),
            ("/launcher_sha256", serde_json::json!(ARTIFACT)),
            ("/pairs/0/pair", serde_json::json!(20)),
        ] {
            let mut raw = original.clone();
            *raw.pointer_mut(pointer).unwrap() = value;
            assert!(
                validate(
                    &serde_json::to_vec(&raw).unwrap(),
                    SOURCE,
                    ARTIFACT,
                    3939048,
                    OUTPUT
                )
                .is_err(),
                "{pointer}"
            );
        }
    }
}
