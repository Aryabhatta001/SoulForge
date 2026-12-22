"""Tests for static background service audit (roadmap 0.5.1)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from service_audit import audit_python_service


class ServiceAuditTests(unittest.TestCase):
    def test_detects_polling_and_worker_spawn(self):
        src = b"""import time
import threading

def worker():
    while True:
        time.sleep(1)

t = threading.Thread(target=worker)
"""
        rep = audit_python_service(src, module_id="svc.py")
        kinds = {f["kind"] for f in rep["findings"]}
        self.assertEqual(kinds, {"polling_loop", "worker_spawn"})
        self.assertIsNone(rep["measured_savings"])


if __name__ == "__main__":
    unittest.main()
