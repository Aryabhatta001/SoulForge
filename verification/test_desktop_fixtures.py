"""Regression tests over the 2 permitted Electron desktop fixtures (roadmap 0.4)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "verification/fixtures/desktop"
sys.path.insert(0, str(ROOT / "intelligence"))

from desktop_inventory import analyze_electron_source


class DesktopFixtureTests(unittest.TestCase):
    def test_secure_and_insecure_desktop_fixtures(self):
        secure = analyze_electron_source((FIXTURES / "secure_main.js").read_bytes(), module_id="secure_main.js")
        self.assertEqual(len(secure["windows"]), 1)
        self.assertEqual(len(secure["menus"]), 1)
        self.assertEqual([(r["api"], r["target"]) for r in secure["routes"]], [("loadFile", "index.html")])
        self.assertEqual(secure["unknowns"], [])

        insecure = analyze_electron_source((FIXTURES / "insecure_main.js").read_bytes(), module_id="insecure_main.js")
        self.assertEqual(len(insecure["windows"]), 1)
        self.assertEqual([(r["api"], r["target"]) for r in insecure["routes"]], [("loadURL", "https://example.invalid/app")])
        reasons = [u["reason"] for u in insecure["unknowns"]]
        self.assertTrue(any("nodeIntegration" in r for r in reasons))
        self.assertTrue(any("contextIsolation" in r for r in reasons))


if __name__ == "__main__":
    unittest.main()
