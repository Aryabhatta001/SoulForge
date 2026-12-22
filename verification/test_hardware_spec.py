"""Tests for read-only hardware interface validator (roadmap 0.8.1)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from hardware_spec import validate_hardware_interface


class HardwareSpecTests(unittest.TestCase):
    def test_accepts_read_only_and_rejects_forbidden(self):
        rep = validate_hardware_interface({
            "device": "sensor-v1",
            "supported_read_only": ["read_temp"],
            "unsupported": ["calibrate"],
            "requested_capabilities": ["read_temp"],
        })
        self.assertTrue(rep["read_only"])
        self.assertFalse(rep["oem_replacement_promise"])

        with self.assertRaisesRegex(ValueError, "forbidden"):
            validate_hardware_interface({
                "device": "sensor-v1",
                "requested_capabilities": ["firmware_write"],
            })


if __name__ == "__main__":
    unittest.main()
