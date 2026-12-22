"""Tests for hybrid reconstruction conflict resolver (roadmap 0.6.1)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from hybrid import EvidenceClaim, resolve_hybrid_claims


class HybridTests(unittest.TestCase):
    def test_detects_conflict_and_declares_retained_proprietary(self):
        claims = [
            EvidenceClaim("mod_a", "exit_code", "0", "static"),
            EvidenceClaim("mod_a", "exit_code", "1", "observed"),
            EvidenceClaim("vendor_dll", "mode", "passthrough", "manifest", proprietary_retained=True),
        ]
        rep = resolve_hybrid_claims(claims)
        self.assertEqual(rep["status"], "conflict")
        self.assertEqual(len(rep["conflicts"]), 1)
        self.assertEqual(rep["retained_proprietary_modules"], ["vendor_dll"])


if __name__ == "__main__":
    unittest.main()
