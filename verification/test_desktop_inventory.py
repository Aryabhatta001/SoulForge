"""Tests for static Electron / desktop analyzer (roadmap 0.4)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from desktop_inventory import analyze_electron_source


class DesktopInventoryTests(unittest.TestCase):
    def test_windows_routes_menus_ipc_and_security_unknowns(self):
        src = b"""const win = new BrowserWindow({
  webPreferences: {
    nodeIntegration: true,
    contextIsolation: false
  }
});
win.loadFile('index.html');
Menu.buildFromTemplate([{ label: 'File' }]);
ipcMain.handle('job:open', () => {});
ipcRenderer.invoke('job:open');
"""
        report = analyze_electron_source(src, module_id="main.js")
        self.assertEqual(len(report["windows"]), 1)
        self.assertEqual([(r["api"], r["target"]) for r in report["routes"]], [("loadFile", "index.html")])
        self.assertEqual(len(report["menus"]), 1)
        self.assertEqual({(c["side"], c["channel"]) for c in report["ipc_channels"]}, {("main", "job:open"), ("renderer", "job:open")})
        reasons = [u["reason"] for u in report["unknowns"]]
        self.assertTrue(any("nodeIntegration" in r for r in reasons))
        self.assertTrue(any("contextIsolation" in r for r in reasons))


if __name__ == "__main__":
    unittest.main()
