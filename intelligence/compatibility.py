"""Deterministic observable-contract compatibility engine (roadmap 0.3.1)."""
from dataclasses import dataclass
import json
from typing import Literal

Severity = Literal["breaking", "non_breaking", "unknown"]
SCHEMA_VERSION = "1"


@dataclass(frozen=True)
class Observation:
    """Strict, exact observable behavior record for a program run."""

    stdout: str
    stderr: str
    exit_code: int
    files: dict[str, str]
    cli_flags: tuple[str, ...] = ()

    def __post_init__(self) -> None:
        if not isinstance(self.stdout, str) or not isinstance(self.stderr, str):
            raise ValueError("stdout and stderr must be exact strings")
        if not isinstance(self.exit_code, int) or isinstance(self.exit_code, bool):
            raise ValueError("exit_code must be an integer")
        if not isinstance(self.files, dict) or not all(
            isinstance(k, str) and isinstance(v, str) for k, v in self.files.items()
        ):
            raise ValueError("files must map string paths to string digests")


def compare_observations(baseline: Observation, candidate: Observation, *, unknown_fields: tuple[str, ...] = ()) -> dict:
    """Compare baseline and candidate observations with zero silent breaking changes."""
    differences = []

    if baseline.exit_code != candidate.exit_code:
        differences.append({
            "field": "exit_code",
            "severity": "breaking",
            "baseline": baseline.exit_code,
            "candidate": candidate.exit_code,
            "reason": "exit code changed",
        })

    if baseline.stdout != candidate.stdout:
        differences.append({
            "field": "stdout",
            "severity": "breaking",
            "baseline": baseline.stdout,
            "candidate": candidate.stdout,
            "reason": "stdout differs (exact UTF-8 and newline match required)",
        })

    if baseline.stderr != candidate.stderr:
        differences.append({
            "field": "stderr",
            "severity": "breaking",
            "baseline": baseline.stderr,
            "candidate": candidate.stderr,
            "reason": "stderr differs (exact UTF-8 and newline match required)",
        })

    base_files = set(baseline.files)
    cand_files = set(candidate.files)
    for path in sorted(base_files - cand_files):
        differences.append({
            "field": f"files.{path}",
            "severity": "breaking",
            "baseline": baseline.files[path],
            "candidate": None,
            "reason": "expected output file missing",
        })
    for path in sorted(cand_files - base_files):
        differences.append({
            "field": f"files.{path}",
            "severity": "breaking",
            "baseline": None,
            "candidate": candidate.files[path],
            "reason": "unexpected output file added",
        })
    for path in sorted(base_files & cand_files):
        if baseline.files[path] != candidate.files[path]:
            differences.append({
                "field": f"files.{path}",
                "severity": "breaking",
                "baseline": baseline.files[path],
                "candidate": candidate.files[path],
                "reason": "output file digest changed",
            })

    base_flags = set(baseline.cli_flags)
    cand_flags = set(candidate.cli_flags)
    for flag in sorted(base_flags - cand_flags):
        differences.append({
            "field": f"cli_flags.{flag}",
            "severity": "breaking",
            "baseline": flag,
            "candidate": None,
            "reason": "CLI flag removed",
        })
    for flag in sorted(cand_flags - base_flags):
        differences.append({
            "field": f"cli_flags.{flag}",
            "severity": "non_breaking",
            "baseline": None,
            "candidate": flag,
            "reason": "optional CLI flag added",
        })

    for field in sorted(set(unknown_fields)):
        differences.append({
            "field": field,
            "severity": "unknown",
            "baseline": None,
            "candidate": None,
            "reason": "semantics not statically or observationally verified",
        })

    has_breaking = any(d["severity"] == "breaking" for d in differences)
    has_unknown = any(d["severity"] == "unknown" for d in differences)
    if has_breaking:
        status = "incompatible"
    elif has_unknown:
        status = "needs_review"
    else:
        status = "compatible"

    return {
        "version": SCHEMA_VERSION,
        "status": status,
        "breaking_count": sum(1 for d in differences if d["severity"] == "breaking"),
        "non_breaking_count": sum(1 for d in differences if d["severity"] == "non_breaking"),
        "unknown_count": sum(1 for d in differences if d["severity"] == "unknown"),
        "differences": differences,
    }


def dumps_compatibility_report(report: dict) -> str:
    """Serialize a compatibility report deterministically with LF line endings."""
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
