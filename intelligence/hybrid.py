"""Hybrid reconstruction evidence conflict resolver (roadmap 0.6.1)."""
from dataclasses import asdict, dataclass
import json


@dataclass(frozen=True)
class EvidenceClaim:
    """One static or observed behavior claim for a module."""

    module: str
    aspect: str
    value: str
    source: str
    proprietary_retained: bool = False


def resolve_hybrid_claims(claims: list[EvidenceClaim]) -> dict:
    """Group claims by (module, aspect), flag conflicts, and declare retained proprietary parts."""
    grouped: dict[tuple[str, str], list[EvidenceClaim]] = {}
    retained: set[str] = set()

    for claim in claims:
        grouped.setdefault((claim.module, claim.aspect), []).append(claim)
        if claim.proprietary_retained:
            retained.add(claim.module)

    conflicts = []
    agreed = []
    for (module, aspect), items in sorted(grouped.items()):
        values = sorted({c.value for c in items})
        if len(values) > 1:
            conflicts.append({
                "module": module,
                "aspect": aspect,
                "values": values,
                "claims": [asdict(c) for c in items],
            })
        else:
            agreed.append({"module": module, "aspect": aspect, "value": values[0]})

    return {
        "version": "1",
        "status": "conflict" if conflicts else "consistent",
        "agreed": agreed,
        "conflicts": conflicts,
        "retained_proprietary_modules": sorted(retained),
    }


def dumps_hybrid_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
