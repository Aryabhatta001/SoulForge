"""Tests for observable-contract compatibility engine (roadmap 0.3.1)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from compatibility import Observation, compare_observations, dumps_compatibility_report


class CompatibilityTests(unittest.TestCase):
    def test_compatible_and_non_breaking(self):
        base = Observation(stdout="ok\n", stderr="", exit_code=0, files={"out.txt": "abc"}, cli_flags=("--input",))
        same = Observation(stdout="ok\n", stderr="", exit_code=0, files={"out.txt": "abc"}, cli_flags=("--input",))
        rep = compare_observations(base, same)
        self.assertEqual(rep["status"], "compatible")
        self.assertEqual(rep["differences"], [])
        self.assertEqual(dumps_compatibility_report(rep), dumps_compatibility_report(compare_observations(base, same)))

        added = Observation(stdout="ok\n", stderr="", exit_code=0, files={"out.txt": "abc"}, cli_flags=("--input", "--verbose"))
        rep2 = compare_observations(base, added)
        self.assertEqual(rep2["status"], "compatible")
        self.assertEqual(rep2["non_breaking_count"], 1)

    def test_breaking_differences_never_silent(self):
        base = Observation(stdout="ok\n", stderr="", exit_code=0, files={"a.txt": "111"}, cli_flags=("--input",))
        cand = Observation(stdout="ok\r\n", stderr="warn\n", exit_code=2, files={"b.txt": "222"}, cli_flags=())
        rep = compare_observations(base, cand)
        self.assertEqual(rep["status"], "incompatible")
        fields = {d["field"] for d in rep["differences"] if d["severity"] == "breaking"}
        self.assertEqual(fields, {"exit_code", "stdout", "stderr", "files.a.txt", "files.b.txt", "cli_flags.--input"})

    def test_unknown_semantics_require_review(self):
        base = Observation(stdout="ok\n", stderr="", exit_code=0, files={})
        rep = compare_observations(base, base, unknown_fields=("locale_sorting",))
        self.assertEqual(rep["status"], "needs_review")
        self.assertEqual(rep["unknown_count"], 1)

    def test_reject_bool_exit_code(self):
        with self.assertRaises(ValueError):
            Observation(stdout="", stderr="", exit_code=True, files={})


if __name__ == "__main__":
    unittest.main()
