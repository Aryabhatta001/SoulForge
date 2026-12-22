"""Tests for permitted runtime trace correlator (roadmap 0.5)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from runtime_traces import TraceObservation, correlate_traces


class RuntimeTracesTests(unittest.TestCase):
    def test_correlate_and_reject_unauthorized(self):
        obs = [
            TraceObservation("t1", "file", "out.txt", requirement_id="REQ-1"),
            TraceObservation("t2", "registry", "HKCU\\App", requirement_id=None),
        ]
        rep = correlate_traces(obs)
        self.assertEqual(rep["total_observations"], 2)
        self.assertEqual(list(rep["requirements"].keys()), ["REQ-1"])
        self.assertEqual(rep["unlinked_count"], 1)

        with self.assertRaisesRegex(ValueError, "unauthorized"):
            correlate_traces([TraceObservation("t3", "process", "cmd.exe", permitted=False)])


if __name__ == "__main__":
    unittest.main()
