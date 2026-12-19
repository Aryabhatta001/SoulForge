"""Tests for inventory v2 static analyzer and worker inventory action."""
import difflib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from inventory import LIMIT, build_inventory, dumps_inventory

EXAMPLE_PATH = ROOT / "intelligence/proposals/inventory-v2.example.json"

SAMPLE_SOURCE = """import argparse
import importlib
import os
from pathlib import Path
import requests
from . import helpers


class ReportWriter:
    def write(self, path, text):
        Path(path).write_text(text, encoding="utf-8")


def build_parser():
    parser = argparse.ArgumentParser(description="Format a local report")
    parser.add_argument("--input", "-i", type=str, required=True, help="Input file path")
    parser.add_argument("--limit", type=int, default=10, help="Maximum lines to read")
    parser.add_argument("--plugin", default=os.environ.get("REPORT_PLUGIN"))
    return parser


def main():
    args = build_parser().parse_args()
    if args.plugin:
        importlib.import_module(args.plugin)
    data = Path(args.input).read_text(encoding="utf-8")
    ReportWriter().write("out.txt", data[:args.limit])


if __name__ == "__main__":
    main()
""".encode("utf-8")


class InventoryV2Tests(unittest.TestCase):
    def test_sample_matches_example_byte_for_byte_and_key_order(self):
        example_bytes = EXAMPLE_PATH.read_bytes()
        example_text = example_bytes.decode("utf-8")
        example_data = json.loads(example_text)

        report = build_inventory(SAMPLE_SOURCE, "sample-report-cli")
        actual_version = report["analyzer_python_version"]
        self.assertRegex(actual_version, r"^\d+\.\d+\.\d+$")

        # Replace only analyzer_python_version with the example's value.
        actual_text = dumps_inventory(report).replace(
            f'"analyzer_python_version": "{actual_version}"',
            f'"analyzer_python_version": "{example_data["analyzer_python_version"]}"',
            1,
        )
        diff = "".join(
            difflib.unified_diff(
                example_text.splitlines(keepends=True),
                actual_text.splitlines(keepends=True),
                fromfile="example",
                tofile="actual",
            )
        )
        self.assertEqual(actual_text.encode("utf-8"), example_bytes, f"\n{diff}")

        # Verify top-level and item key ordering match the example.
        actual_data = json.loads(actual_text)
        self.assertEqual(list(actual_data.keys()), list(example_data.keys()))
        for key in example_data:
            if isinstance(example_data[key], list):
                for idx, (exp_item, act_item) in enumerate(zip(example_data[key], actual_data[key])):
                    self.assertEqual(
                        list(act_item.keys()),
                        list(exp_item.keys()),
                        f"key order mismatch at {key}[{idx}]",
                    )

    def test_determinism(self):
        first = dumps_inventory(build_inventory(SAMPLE_SOURCE, "det")).encode("utf-8")
        second = dumps_inventory(build_inventory(SAMPLE_SOURCE, "det")).encode("utf-8")
        self.assertEqual(first, second)

    def test_nested_functions_and_duplicate_names(self):
        src = b"""def outer():
    def inner():
        return 1
    def inner():
        return 2
    return inner()
"""
        report = build_inventory(src, "nested")
        syms = report["symbols"]
        self.assertEqual(len(syms), 3)
        outer, inner1, inner2 = syms
        self.assertIsNone(outer["parent_id"])
        self.assertEqual(inner1["parent_id"], outer["id"])
        self.assertEqual(inner2["parent_id"], outer["id"])
        self.assertEqual(inner1["qualified_name"], "outer.inner")
        self.assertEqual(inner2["qualified_name"], "outer.inner")
        self.assertNotEqual(inner1["id"], inner2["id"])

    def test_aliases_dynamic_imports_side_effects_and_unknowns(self):
        src = b"""import os as o
from subprocess import run as r
from pathlib import Path as P
import requests as req
from . import util

__import__("json")
eval("1")
exec("x=1")
open("a.txt").read()
r(["echo", "hi"])
o.system("ls")
P("b.txt").write_text("hi")
getattr(o, "system")
req.get("https://example.invalid")
"""
        report = build_inventory(src, "fx")
        self.assertTrue(any(i["classification"] == "relative" and i["module"] == "." for i in report["imports"]))
        self.assertEqual([(d["api"], d["target"]) for d in report["dynamic_imports"]], [("__import__", "json")])
        apis = {(s["category"], s["api"]) for s in report["side_effects"]}
        self.assertIn(("eval_exec", "eval"), apis)
        self.assertIn(("eval_exec", "exec"), apis)
        self.assertIn(("file", "open"), apis)
        self.assertIn(("file", "Path.write_text"), apis)
        self.assertIn(("process", "subprocess.run"), apis)
        self.assertIn(("process", "os.system"), apis)
        reasons = [u["reason"] for u in report["unknowns"]]
        self.assertTrue(any("getattr" in reason for reason in reasons), reasons)
        self.assertTrue(any("third-party call not analyzed" in reason for reason in reasons), reasons)

    def test_syntax_error_and_size_limit(self):
        with self.assertRaises(SyntaxError):
            build_inventory(b"def broken(:\n", "bad")
        with self.assertRaisesRegex(ValueError, "exceeds"):
            build_inventory(b"x" * (LIMIT + 1), "big")

    def test_syntax_warning_no_stderr_and_worker_ordering(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("projects", "artifacts"):
                (root / name).mkdir()
            src = root / "warn.py"
            src.write_text('print("\\d+")\n', encoding="utf-8")

            def run_worker(*args):
                return subprocess.run(
                    [sys.executable, "-I", ROOT / "intelligence/worker.py", *args],
                    cwd=root,
                    capture_output=True,
                    text=True,
                    encoding="utf-8",
                )

            res = run_worker("import", "demo", str(src), "--workspace", str(root))
            self.assertEqual(res.returncode, 0, res.stderr)

            # inventory before analyze must fail with "run analyze first" and create no artifacts folder.
            before = run_worker("inventory", "demo", "--workspace", str(root))
            self.assertNotEqual(before.returncode, 0)
            self.assertIn("run analyze first", before.stderr)
            self.assertFalse((root / "artifacts/job-demo").exists())

            # analyze still succeeds afterwards.
            analyzed = run_worker("analyze", "demo", "--workspace", str(root))
            self.assertEqual(analyzed.returncode, 0, analyzed.stderr)
            self.assertEqual(analyzed.stderr, "")

            # inventory now succeeds with empty stderr.
            inv1 = run_worker("inventory", "demo", "--workspace", str(root))
            self.assertEqual(inv1.returncode, 0, inv1.stderr)
            self.assertEqual(inv1.stderr, "")
            inv_path = root / "artifacts/job-demo/inventory.json"
            original = inv_path.read_bytes()

            # inventory twice fails without changing the file.
            inv2 = run_worker("inventory", "demo", "--workspace", str(root))
            self.assertNotEqual(inv2.returncode, 0)
            self.assertEqual(inv_path.read_bytes(), original)


if __name__ == "__main__":
    unittest.main()
