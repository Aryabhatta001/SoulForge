"""Conversion rules of verification/resource_sampler.py (Linux /proc sampler)."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))


def poll(t_us, rss=1000, private=100, ticks=0, processes=1):
    return {"t_us": t_us, "processes": processes, "rss_bytes": rss, "private_bytes": private, "cpu_ticks": ticks}


@unittest.skipUnless(sys.platform.startswith("linux"), "sampler is Linux /proc only")
class ConversionTests(unittest.TestCase):
    def setUp(self):
        import resource_sampler
        self.sampler = resource_sampler
        self.tick = resource_sampler.TICK_MS

    def run_with(self, polls, startup_us=1500):
        return {"startup_us": startup_us, "polls": polls}

    def test_buckets_keep_peaks_and_relative_cpu(self):
        core, reason = self.sampler.to_core_run(self.run_with([
            poll(100, rss=10, private=1, ticks=5),
            poll(900, rss=30, private=3, ticks=5, processes=2),
            poll(1200, rss=20, private=2, ticks=6),
            poll(2100, rss=15, private=2, ticks=7),
        ]))
        self.assertIsNone(reason)
        self.assertEqual(core["startup_ms"], 1)
        self.assertEqual([s["elapsed_ms"] for s in core["samples"]], [0, 1, 2])
        first = core["samples"][0]
        self.assertEqual((first["working_set_bytes"], first["private_bytes"], first["process_count"]), (30, 3, 2))
        self.assertEqual(first["cpu_ms"], 0)
        self.assertEqual(core["samples"][-1]["cpu_ms"], round(2 * self.tick))

    def test_single_live_millisecond_is_refused_not_padded(self):
        core, reason = self.sampler.to_core_run(self.run_with([poll(100), poll(600)], startup_us=500))
        self.assertIsNone(core)
        self.assertIn("only 1 distinct live millisecond", reason)

    def test_late_first_sample_is_refused(self):
        _, reason = self.sampler.to_core_run(self.run_with([poll(1100), poll(2100)]))
        self.assertIn("first live sample later than 1 ms", reason)

    def test_exit_before_startup_is_refused(self):
        _, reason = self.sampler.to_core_run(self.run_with([poll(0), poll(1100)], startup_us=3200))
        self.assertIn("precedes startup", reason)

    def test_missing_stdout_is_refused(self):
        _, reason = self.sampler.to_core_run(self.run_with([poll(0), poll(1100)], startup_us=None))
        self.assertIn("startup undefined", reason)

    def test_decreasing_cpu_is_refused_not_clamped(self):
        _, reason = self.sampler.to_core_run(self.run_with([poll(0, ticks=5), poll(1100, ticks=4)]))
        self.assertIn("CPU decreased", reason)

    def test_sampler_measures_its_own_child_tree(self):
        result = self.sampler.run_once([sys.executable, "-I", "-c", "import time; print('x'); time.sleep(0.05)"],
                                       ".", "0" * 64)
        self.assertEqual(result["exit_code"], 0)
        self.assertFalse(result["stdout_match"])
        self.assertGreaterEqual(len(result["polls"]), 2)
        self.assertTrue(all(p["processes"] == 1 and p["rss_bytes"] > 0 for p in result["polls"]))
        self.assertIsNotNone(result["startup_us"])

    def test_helper_children_are_counted(self):
        code = ("import subprocess, sys, time; "
                "p = subprocess.Popen([sys.executable, '-I', '-c', 'import time; time.sleep(0.2)']); "
                "time.sleep(0.1); print('x', flush=True); p.wait()")
        result = self.sampler.run_once([sys.executable, "-I", "-c", code], ".", "0" * 64)
        self.assertEqual(max(p["processes"] for p in result["polls"]), 2)


if __name__ == "__main__":
    unittest.main()
