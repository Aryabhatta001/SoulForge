"""Provenance-tracked strategy experiment evaluator with rollback gate (roadmap 0.9.1)."""
from dataclasses import dataclass
import json


@dataclass(frozen=True)
class StrategyExperiment:
    """Immutable record for a prompt/model strategy comparison."""

    experiment_id: str
    baseline_id: str
    metric_name: str
    baseline_score: float
    candidate_score: float
    min_improvement: float
    held_out_passed: bool
    rollback_verified: bool
    provenance_ref: str
    approved: bool = False


def evaluate_experiment(exp: StrategyExperiment) -> dict:
    """Decide whether a strategy experiment qualifies for promotion."""
    improvement = round(exp.candidate_score - exp.baseline_score, 6)
    reasons = []
    if not exp.approved:
        reasons.append("experiment is not human-approved")
    if improvement < exp.min_improvement:
        reasons.append(f"improvement {improvement} below threshold {exp.min_improvement}")
    if not exp.held_out_passed:
        reasons.append("held-out gates failed")
    if not exp.rollback_verified:
        reasons.append("rollback drill not verified")
    if not exp.provenance_ref.strip():
        reasons.append("missing provenance_ref")

    return {
        "version": "1",
        "experiment_id": exp.experiment_id,
        "baseline_id": exp.baseline_id,
        "metric_name": exp.metric_name,
        "improvement": improvement,
        "decision": "promote" if not reasons else "hold",
        "rollback_target": exp.baseline_id,
        "blocking_reasons": reasons,
    }


def dumps_experiment_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
