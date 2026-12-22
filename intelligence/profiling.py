"""Memory profiling evidence comparator (roadmap 0.1.2). Separates measured data from hypotheses."""
from dataclasses import asdict, dataclass
import json
import statistics


@dataclass(frozen=True)
class ResourceSample:
    """One raw measured sample for a specific machine and workload."""

    label: str
    machine_id: str
    workload_id: str
    peak_rss_bytes: int
    elapsed_ms: float

    def __post_init__(self) -> None:
        if self.peak_rss_bytes < 0:
            raise ValueError("peak_rss_bytes must be non-negative")
        if self.elapsed_ms < 0:
            raise ValueError("elapsed_ms must be non-negative")
        if not self.machine_id.strip() or not self.workload_id.strip():
            raise ValueError("machine_id and workload_id are required")


def _summarize(samples: list[ResourceSample]) -> dict:
    rss = [s.peak_rss_bytes for s in samples]
    ms = [s.elapsed_ms for s in samples]
    return {
        "sample_count": len(samples),
        "peak_rss_min_bytes": min(rss),
        "peak_rss_median_bytes": statistics.median(rss),
        "peak_rss_max_bytes": max(rss),
        "elapsed_median_ms": statistics.median(ms),
        "raw_samples": [asdict(s) for s in samples],
    }


def compare_profiles(
    baseline: list[ResourceSample],
    candidate: list[ResourceSample],
    *,
    hypotheses: list[str] | None = None,
) -> dict:
    """Compare baseline and candidate raw samples on the same machine and workload."""
    if not baseline or not candidate:
        raise ValueError("baseline and candidate must each contain at least one sample")

    machines = {s.machine_id for s in (*baseline, *candidate)}
    workloads = {s.workload_id for s in (*baseline, *candidate)}
    if len(machines) != 1 or len(workloads) != 1:
        raise ValueError("samples must share identical machine_id and workload_id")

    base_summary = _summarize(baseline)
    cand_summary = _summarize(candidate)
    delta_bytes = cand_summary["peak_rss_median_bytes"] - base_summary["peak_rss_median_bytes"]

    return {
        "version": "1",
        "machine_id": next(iter(machines)),
        "workload_id": next(iter(workloads)),
        "measured": {
            "baseline": base_summary,
            "candidate": cand_summary,
            "median_rss_delta_bytes": delta_bytes,
            "memory_improved": delta_bytes < 0,
        },
        "hypotheses": [
            {"text": h.strip(), "verified": False}
            for h in (hypotheses or [])
            if h.strip()
        ],
    }


def dumps_profile_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
