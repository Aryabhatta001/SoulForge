"""Tests for strategy experiment evaluator and rollback gate (roadmap 0.9.1)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from experiments import StrategyExperiment, evaluate_experiment


class ExperimentTests(unittest.TestCase):
    def test_promote_only_when_all_gates_pass(self):
        passing = StrategyExperiment(
            experiment_id="exp-1",
            baseline_id="base-v1",
            metric_name="pass_rate",
            baseline_score=0.70,
            candidate_score=0.85,
            min_improvement=0.05,
            held_out_passed=True,
            rollback_verified=True,
            provenance_ref="runs/exp-1.json",
            approved=True,
        )
        rep = evaluate_experiment(passing)
        self.assertEqual(rep["decision"], "promote")
        self.assertEqual(rep["blocking_reasons"], [])
        self.assertEqual(rep["rollback_target"], "base-v1")

    def test_holds_on_failed_gates(self):
        failing = StrategyExperiment(
            experiment_id="exp-2",
            baseline_id="base-v1",
            metric_name="pass_rate",
            baseline_score=0.80,
            candidate_score=0.81,
            min_improvement=0.05,
            held_out_passed=False,
            rollback_verified=False,
            provenance_ref="",
            approved=False,
        )
        rep = evaluate_experiment(failing)
        self.assertEqual(rep["decision"], "hold")
        self.assertEqual(len(rep["blocking_reasons"]), 5)


if __name__ == "__main__":
    unittest.main()
