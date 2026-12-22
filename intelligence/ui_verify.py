"""Deterministic UI workflow and accessibility verification comparator (roadmap 0.4.2)."""
from dataclasses import dataclass
import json


@dataclass(frozen=True)
class UiStep:
    """One interaction/accessibility step in an expected or observed UI workflow."""

    screen: str
    action: str
    label: str
    role: str = ""
    has_accessible_name: bool = True


def verify_ui_workflow(expected: list[UiStep], observed: list[UiStep]) -> dict:
    """Compare expected and observed UI steps and report workflow/accessibility divergence."""
    mismatches = []
    limit = max(len(expected), len(observed))

    for index in range(limit):
        exp = expected[index] if index < len(expected) else None
        obs = observed[index] if index < len(observed) else None
        if exp is None:
            mismatches.append({
                "step": index + 1,
                "kind": "unexpected_step",
                "expected": None,
                "observed": f"{obs.screen}:{obs.action}:{obs.label}",
            })
        elif obs is None:
            mismatches.append({
                "step": index + 1,
                "kind": "missing_step",
                "expected": f"{exp.screen}:{exp.action}:{exp.label}",
                "observed": None,
            })
        else:
            if (exp.screen, exp.action, exp.label, exp.role) != (obs.screen, obs.action, obs.label, obs.role):
                mismatches.append({
                    "step": index + 1,
                    "kind": "step_divergence",
                    "expected": f"{exp.screen}:{exp.action}:{exp.label}:{exp.role}",
                    "observed": f"{obs.screen}:{obs.action}:{obs.label}:{obs.role}",
                })
            if exp.has_accessible_name and not obs.has_accessible_name:
                mismatches.append({
                    "step": index + 1,
                    "kind": "accessibility_missing_name",
                    "expected": f"{exp.screen}:{exp.label} accessible name required",
                    "observed": "missing accessible name",
                })

    return {
        "version": "1",
        "status": "pass" if not mismatches else "fail",
        "expected_count": len(expected),
        "observed_count": len(observed),
        "mismatch_count": len(mismatches),
        "mismatches": mismatches,
    }


def dumps_ui_verify_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
