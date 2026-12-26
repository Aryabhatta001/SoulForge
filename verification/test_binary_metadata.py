"""Tests for authorized binary metadata inspector (roadmap 0.6)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from binary_metadata import inspect_binary_metadata


class BinaryMetadataTests(unittest.TestCase):
    def test_requires_authorization_and_license(self):
        with self.assertRaisesRegex(ValueError, "authorization"):
            inspect_binary_metadata(b"MZtest", fixture_id="f1", authorized=False, license_ref="Apache-2.0")
        with self.assertRaisesRegex(ValueError, "license_ref"):
            inspect_binary_metadata(b"MZtest", fixture_id="f1", authorized=True, license_ref="")

    def test_detects_header_format_and_marks_unknowns(self):
        pe = inspect_binary_metadata(b"MZ\x90\x00", fixture_id="pe-sample", authorized=True, license_ref="Apache-2.0")
        self.assertEqual(pe["format"], "pe_coff")
        self.assertTrue(any(u["aspect"] == "behavior" for u in pe["unknowns"]))

        elf = inspect_binary_metadata(b"\x7fELF\x02\x01", fixture_id="elf-sample", authorized=True, license_ref="Apache-2.0")
        self.assertEqual(elf["format"], "elf")

        unk = inspect_binary_metadata(b"RAWDATA", fixture_id="unk-sample", authorized=True, license_ref="Apache-2.0")
        self.assertEqual(unk["format"], "unknown")
        self.assertTrue(any(u["aspect"] == "format" for u in unk["unknowns"]))


if __name__ == "__main__":
    unittest.main()
