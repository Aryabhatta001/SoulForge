"""Tests for static UI structure and asset inventory (roadmap 0.4.1)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from ui_inventory import analyze_ui_source


class UiInventoryTests(unittest.TestCase):
    def test_extracts_components_actions_assets_and_unknowns(self):
        src = b"""export function SettingsScreen() {
  return (
    <main>
      <img src="/logo.png" />
      <a href="/help">Help</a>
      <button onClick={saveSettings}>Save</button>
    </main>
  );
}
"""
        report = analyze_ui_source(src, screen_id="settings")
        self.assertEqual([c["name"] for c in report["components"]], ["SettingsScreen"])
        self.assertEqual(len(report["assets"]), 1)
        self.assertFalse(report["assets"][0]["approved"])
        kinds = {a["kind"] for a in report["actions"]}
        self.assertEqual(kinds, {"link", "onClick"})
        reasons = [u["reason"] for u in report["unknowns"]]
        self.assertTrue(any("human approval" in r for r in reasons))
        self.assertTrue(any("dynamic onClick" in r for r in reasons))


if __name__ == "__main__":
    unittest.main()
