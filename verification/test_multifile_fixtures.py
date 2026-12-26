"""Regression tests over the 5 licensed multi-file Python fixtures (roadmap 0.2)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "verification/fixtures/multifile"
sys.path.insert(0, str(ROOT / "intelligence"))

from multifile import analyze_project


class MultifileFixtureTests(unittest.TestCase):
    def test_basic_pkg(self):
        rep = analyze_project(FIXTURES / "basic_pkg", project_id="mf-basic")
        self.assertEqual(rep["packages"], ["pkg"])
        self.assertEqual(rep["summary"]["file_count"], 3)
        self.assertEqual(rep["summary"]["cycle_count"], 0)
        self.assertEqual(rep["summary"]["unsupported_dependency_count"], 0)
        self.assertTrue(any(e["source_module"] == "main" and e["target_module"] == "pkg.fmt" and e["classification"] == "local" for e in rep["edges"]))

    def test_relative_nested(self):
        rep = analyze_project(FIXTURES / "relative_nested", project_id="mf-nested")
        self.assertEqual(rep["packages"], ["app", "app.sub"])
        self.assertEqual(rep["summary"]["file_count"], 4)
        self.assertEqual(rep["summary"]["cycle_count"], 0)
        self.assertEqual(rep["summary"]["unsupported_dependency_count"], 0)
        self.assertTrue(any(e["source_module"] == "app.sub.view" and e["target_module"] == "app.common" and e["classification"] == "local" for e in rep["edges"]))

    def test_cycle_pkg(self):
        rep = analyze_project(FIXTURES / "cycle_pkg", project_id="mf-cycle")
        self.assertEqual(rep["cycles"], [["a", "b"]])
        self.assertEqual(rep["summary"]["cycle_count"], 1)
        self.assertEqual(rep["summary"]["unsupported_dependency_count"], 0)

    def test_unsupported_third_party(self):
        rep = analyze_project(FIXTURES / "unsupported_third_party", project_id="mf-third-party")
        self.assertEqual(rep["summary"]["unsupported_dependency_count"], 1)
        self.assertEqual(rep["unsupported_dependencies"][0]["target_module"], "requests")
        self.assertEqual(rep["unsupported_dependencies"][0]["classification"], "third_party")
        self.assertTrue(any("third-party call not analyzed" in u["reason"] for u in rep["unknowns"]))

    def test_dynamic_and_escape(self):
        rep = analyze_project(FIXTURES / "dynamic_and_escape", project_id="mf-dynamic")
        self.assertEqual(rep["summary"]["unsupported_dependency_count"], 1)
        self.assertEqual(rep["unsupported_dependencies"][0]["classification"], "unresolved")
        self.assertEqual(len(rep["dynamic_imports"]), 1)
        self.assertEqual(rep["dynamic_imports"][0]["api"], "importlib.import_module")
        self.assertTrue(any("non-constant module argument" in u["reason"] for u in rep["unknowns"]))


if __name__ == "__main__":
    unittest.main()
