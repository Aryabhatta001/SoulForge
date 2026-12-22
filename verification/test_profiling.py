"""Tests for memory profiling comparator (roadmap 0.1.2)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from profiling import ResourceSample, compare_profiles


class ProfilingTests(unittest.TestCase):
    def test_separates_measured_from_hypotheses(self):
        base = [
            ResourceSample("py", "win-1", "cli-small", 40_000_000, 120.0),
            ResourceSample("py", "win-1", "cli-small", 42_000_000, 125.0),
        ]
        cand = [
            ResourceSample("rs", "win-1", "cli-small", 12_000_000, 18.0),
            ResourceSample("rs", "win-1", "cli-small", 14_000_000, 20.0),
        ]
        rep = compare_profiles(base, cand, hypotheses=["Avoids Python interpreter overhead"])
        self.assertTrue(rep["measured"]["memory_improved"])
        self.assertEqual(rep["measured"]["median_rss_delta_bytes"], -28_000_000)
        self.assertEqual(len(rep["measured"]["baseline"]["raw_samples"]), 2)
        self.assertEqual(rep["hypotheses"], [{"text": "Avoids Python interpreter overhead", "verified": False}])

    def test_rejects_mismatched_machine_or_workload(self):
        s1 = ResourceSample("py", "win-1", "w1", 10, 1.0)
        s2 = ResourceSample("rs", "linux-1", "w1", 5, 1.0)
        with self.assertRaisesRegex(ValueError, "identical"):
            compare_profiles([s1], [s2])


if __name__ == "__main__":
    unittest.main()
