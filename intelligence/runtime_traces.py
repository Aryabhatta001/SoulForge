"""Runtime observation correlator (roadmap 0.5). Accepts only permitted static trace records."""
from dataclasses import asdict, dataclass
import json

ALLOWED_CATEGORIES = frozenset({"file", "registry", "process", "ui"})


@dataclass(frozen=True)
class TraceObservation:
    """One permitted runtime observation record supplied externally."""

    trace_id: str
    category: str
    target: str
    requirement_id: str | None = None
    permitted: bool = True

    def __post_init__(self) -> None:
        if self.category not in ALLOWED_CATEGORIES:
            raise ValueError(f"unsupported observation category: {self.category!r}")
        if not self.trace_id.strip() or not self.target.strip():
            raise ValueError("trace_id and target are required")


def correlate_traces(observations: list[TraceObservation]) -> dict:
    """Correlate permitted observations to requirement IDs without executing anything."""
    by_requirement: dict[str, list[dict]] = {}
    unlinked = []

    for obs in sorted(observations, key=lambda o: (o.category, o.trace_id)):
        if not obs.permitted:
            raise ValueError(f"unauthorized observation rejected: {obs.trace_id}")
        item = asdict(obs)
        if obs.requirement_id:
            by_requirement.setdefault(obs.requirement_id, []).append(item)
        else:
            unlinked.append(item)

    return {
        "version": "1",
        "total_observations": len(observations),
        "requirements": {k: by_requirement[k] for k in sorted(by_requirement)},
        "unlinked_count": len(unlinked),
        "unlinked": unlinked,
    }


def dumps_trace_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
