"""Tests for static multi-file Python project analyzer (roadmap 0.2)."""
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from multifile import MAX_FILE_BYTES, analyze_project, dumps_project


class MultifileTests(unittest.TestCase):
    def test_package_resolution_unsupported_deps_and_determinism(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            pkg = root / "pkg"
            pkg.mkdir()
            (pkg / "__init__.py").write_text("", encoding="utf-8")
            (pkg / "helper.py").write_text(
                "import json\n"
                "def greet(name):\n"
                "    return 'hi ' + name\n",
                encoding="utf-8",
            )
            (pkg / "app.py").write_text(
                "import importlib\n"
                "import requests\n"
                "from . import helper\n"
                "from .. import outside\n"
                "def main():\n"
                "    importlib.import_module(helper.greet('x'))\n"
                "    return requests.get('https://example.invalid')\n",
                encoding="utf-8",
            )
            # __pycache__ must be ignored.
            cache = pkg / "__pycache__"
            cache.mkdir()
            (cache / "ignored.py").write_text("x = 1\n", encoding="utf-8")

            first = analyze_project(root, project_id="demo-pkg")
            second = analyze_project(root, project_id="demo-pkg")
            self.assertEqual(dumps_project(first), dumps_project(second))

            self.assertEqual(first["packages"], ["pkg"])
            self.assertEqual(first["summary"]["file_count"], 3)
            self.assertEqual(first["summary"]["cycle_count"], 0)

            edge_set = {(e["source_module"], e["target_module"], e["classification"]) for e in first["edges"]}
            self.assertIn(("pkg.helper", "json", "stdlib"), edge_set)
            self.assertIn(("pkg.app", "importlib", "stdlib"), edge_set)
            self.assertIn(("pkg.app", "pkg.helper", "local"), edge_set)
            self.assertIn(("pkg.app", "requests", "third_party"), edge_set)
            self.assertIn(("pkg.app", "..", "unresolved"), edge_set)

            unsup = {(e["target_module"], e["classification"]) for e in first["unsupported_dependencies"]}
            self.assertEqual(unsup, {("requests", "third_party"), ("..", "unresolved")})
            self.assertEqual(len(first["dynamic_imports"]), 1)
            self.assertEqual(first["dynamic_imports"][0]["source_module"], "pkg.app")
            reasons = [u["reason"] for u in first["unknowns"]]
            self.assertTrue(any("third-party call not analyzed" in r for r in reasons), reasons)
            self.assertTrue(any("importlib.import_module" in r for r in reasons), reasons)

    def test_cycle_detection(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a.py").write_text("import b\n", encoding="utf-8")
            (root / "b.py").write_text("import a\n", encoding="utf-8")
            report = analyze_project(root, project_id="cycles")
            self.assertEqual(report["cycles"], [["a", "b"]])
            self.assertEqual(report["summary"]["cycle_count"], 1)

    def test_validation_and_size_limits(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            with self.assertRaises(ValueError):
                analyze_project(root / "missing", project_id="bad")
            (root / "big.py").write_bytes(b"a" * (MAX_FILE_BYTES + 1))
            with self.assertRaisesRegex(ValueError, "exceeds"):
                analyze_project(root, project_id="too-big")


if __name__ == "__main__":
    unittest.main()
