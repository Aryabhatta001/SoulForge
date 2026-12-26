"""Independent cross-check of intelligence/multifile.py on the five 0.2 fixtures.

The oracle below is written separately from the analyzer (stdlib ``ast`` and
``sys.stdlib_module_names`` only) and resolves imports against the fixture's own
file tree. It checks the project-level graph claims, and it also records where
the analyzer's per-module inventory disagrees with its own graph.
"""

import ast
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "verification" / "fixtures" / "multifile"
sys.path.insert(0, str(ROOT / "intelligence"))
from multifile import analyze_project  # noqa: E402


def module_name(rel):
    parts = list(rel.with_suffix("").parts)
    if parts[-1] == "__init__":
        parts.pop()
    return ".".join(parts)


def oracle(root):
    files = sorted(p.relative_to(root) for p in root.rglob("*.py"))
    modules = {module_name(f): f for f in files}
    packages = sorted(module_name(f) for f in files if f.name == "__init__.py")
    edges, third_party, unresolved, dynamic = set(), set(), set(), []
    for rel in files:
        here = module_name(rel)
        package = here if rel.name == "__init__.py" else here.rpartition(".")[0]
        tree = ast.parse((root / rel).read_bytes(), filename=str(rel))
        for node in ast.walk(tree):
            targets = []
            if isinstance(node, ast.Import):
                targets = [a.name for a in node.names]
            elif isinstance(node, ast.ImportFrom):
                if node.level:
                    base = package.split(".") if package else []
                    if node.level - 1 > len(base):
                        unresolved.add((here, "." * node.level + (node.module or "")))
                        continue
                    base = base[:len(base) - (node.level - 1)]
                    targets = [".".join(base + ([node.module] if node.module else []))]
                    if not targets[0]:
                        unresolved.add((here, "." * node.level + (node.module or "")))
                        continue
                else:
                    targets = [node.module]
            elif (isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
                  and node.func.attr == "import_module"
                  and isinstance(node.func.value, ast.Name) and node.func.value.id == "importlib"):
                dynamic.append((here, node.lineno))
            for target in targets:
                if target in modules:
                    edges.add((here, target))
                elif target.split(".")[0] in sys.stdlib_module_names:
                    continue
                else:
                    third_party.add((here, target))
    cycles = [sorted(pair) for pair in {tuple(sorted((a, b))) for a, b in edges if (b, a) in edges and a != b}]
    return {"files": len(files), "packages": packages, "edges": edges, "third_party": third_party,
            "unresolved": unresolved, "dynamic": dynamic, "cycles": sorted(cycles)}


CASES = ["basic_pkg", "relative_nested", "cycle_pkg", "unsupported_third_party", "dynamic_and_escape"]


class IndependentMultifileTests(unittest.TestCase):
    def check(self, name):
        root = FIXTURES / name
        expected = oracle(root)
        report = analyze_project(root, project_id="indep-" + name.replace("_", "-"))
        self.assertEqual(report["summary"]["file_count"], expected["files"])
        self.assertEqual(report["packages"], expected["packages"])
        local = {(e["source_module"], e["target_module"]) for e in report["edges"] if e["classification"] == "local"}
        self.assertEqual(local, expected["edges"])
        self.assertEqual(sorted(sorted(c) for c in report["cycles"]), expected["cycles"])
        flagged = {(d["source_module"], d["target_module"], d["classification"]) for d in report["unsupported_dependencies"]}
        self.assertEqual({(s, t) for s, t, c in flagged if c == "third_party"}, expected["third_party"])
        self.assertEqual(len({x for x in flagged if x[2] == "unresolved"}), len(expected["unresolved"]))
        self.assertEqual(len(report["dynamic_imports"]), len(expected["dynamic"]))
        return report, expected

    def test_basic_pkg(self):
        self.check("basic_pkg")

    def test_relative_nested(self):
        self.check("relative_nested")

    def test_cycle_pkg(self):
        self.check("cycle_pkg")

    def test_unsupported_third_party(self):
        self.check("unsupported_third_party")

    def test_dynamic_and_escape(self):
        self.check("dynamic_and_escape")

    @unittest.expectedFailure
    def test_per_module_inventory_agrees_with_graph(self):
        # Known disagreement (handoff to Rudraraj): the nested inventory v2 of
        # basic_pkg/main.py classifies local `pkg.fmt` as third_party and adds a
        # "third-party call not analyzed" unknown, while the graph marks the
        # same edge local. Remove expectedFailure once fixed.
        report, expected = self.check("basic_pkg")
        local_targets = {t for _, t in expected["edges"]}
        for module in report["modules"]:
            for imp in module["inventory"]["imports"]:
                if imp["module"] in local_targets:
                    self.assertNotEqual(imp["classification"], "third_party", (module["path"], imp))


if __name__ == "__main__":
    unittest.main()
