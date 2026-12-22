"""Tests for dependency optimization mapper (roadmap 0.2.2)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from dependencies import evaluate_dependencies


class DependencyMapperTests(unittest.TestCase):
    def test_prohibited_unmapped_and_approved_substitutions(self):
        rep = evaluate_dependencies(
            ["argparse", "requests", "custom_lib", "banned_pkg"],
            prohibited=frozenset({"banned_pkg"}),
            approved_substitutions={"argparse": "clap"},
        )
        self.assertFalse(rep["ready"])
        self.assertEqual(rep["prohibited_found"], ["banned_pkg"])
        self.assertEqual(rep["unmapped_found"], ["custom_lib"])
        by_name = {d["dependency"]: d for d in rep["dependencies"]}
        self.assertEqual(by_name["argparse"]["status"], "approved_substitution")
        self.assertFalse(by_name["argparse"]["equivalent"])
        self.assertEqual(by_name["requests"]["status"], "review_required")
        self.assertEqual(by_name["custom_lib"]["status"], "unmapped")
        self.assertEqual(by_name["banned_pkg"]["status"], "prohibited")

    def test_ready_when_all_mapped_and_allowed(self):
        rep = evaluate_dependencies(["json"], approved_substitutions={"json": "serde_json"})
        self.assertTrue(rep["ready"])


if __name__ == "__main__":
    unittest.main()
