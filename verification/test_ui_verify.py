"""Tests for UI workflow and accessibility verification (roadmap 0.4.2)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from ui_verify import UiStep, verify_ui_workflow


class UiVerifyTests(unittest.TestCase):
    def test_pass_and_divergence_and_accessibility(self):
        exp = [UiStep("home", "click", "Save", "button", True)]
        self.assertEqual(verify_ui_workflow(exp, exp)["status"], "pass")

        obs = [
            UiStep("home", "click", "Submit", "button", False),
            UiStep("home", "click", "Extra", "button", True),
        ]
        rep = verify_ui_workflow(exp, obs)
        self.assertEqual(rep["status"], "fail")
        kinds = {m["kind"] for m in rep["mismatches"]}
        self.assertEqual(kinds, {"step_divergence", "accessibility_missing_name", "unexpected_step"})


if __name__ == "__main__":
    unittest.main()
