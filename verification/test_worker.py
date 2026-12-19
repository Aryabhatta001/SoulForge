import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


class Workflow(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for name in ("projects", "artifacts"):
            (self.root / name).mkdir()

    def worker(self, *args, ok=True):
        result = subprocess.run([sys.executable, "-I", ROOT / "intelligence/worker.py", *args],
                                cwd=self.root, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0 if ok else 1, result.stderr)
        return result

    def test_examples(self):
        self.worker("validate", ROOT / "schemas/example.json")
        self.assertIn("input", self.worker("validate", ROOT / "schemas/invalid.json", ok=False).stderr)

    def test_permissions(self):
        path = self.root / "job.json"
        for key, value in [("permissions", []), ("version", "2"), ("output", "../out"),
                           ("id", "../escape"), ("extra", True)]:
            job = json.loads((ROOT / "schemas/example.json").read_text())
            job[key] = value
            path.write_text(json.dumps(job))
            self.worker("validate", path, ok=False)

    def test_shared_job_contract_cases(self):
        cases = json.loads((ROOT / "verification/fixtures/job-manifests.json").read_text())
        path = self.root / "job-cases.json"
        for case in cases:
            with self.subTest(name=case["name"]):
                path.write_text(json.dumps(case["manifest"]), encoding="utf-8")
                self.worker("validate", path, ok=case["accepted"])

    def test_duplicate_job_fields(self):
        path = self.root / "duplicate-job.json"
        manifest = (ROOT / "schemas/example.json").read_text()
        path.write_text(manifest.replace('{', '{"id":"other",', 1))
        self.assertIn("duplicate", self.worker("validate", path, ok=False).stderr)

    def test_analysis(self):
        src = self.root / "file.py"
        src.write_text("raise Exception()\ndef example(): pass")
        args = ["demo", "--workspace", self.root]
        self.worker("import", "demo", src, "--workspace", self.root)
        src.write_text("invalid syntax")
        self.worker("import", "demo", src, "--workspace", self.root, ok=False)
        self.worker("analyze", *args)
        output = self.root / "artifacts/job-demo/analysis.json"
        original = output.read_bytes()
        self.assertEqual(json.loads(original)["symbols"][0]["name"], "example")
        self.worker("analyze", *args, ok=False)
        self.assertEqual(output.read_bytes(), original)

    def test_tampered_job(self):
        self.worker("import", "demo", ROOT / "verification/greeting.py", "--workspace", self.root)
        path = self.root / "projects/job-demo/job.json"
        path.write_text(path.read_text().replace("demo", "other"))
        self.worker("analyze", "demo", "--workspace", self.root, ok=False)
        self.assertFalse(list((self.root / "artifacts").iterdir()))

    def test_syntax_warning_source(self):
        src = self.root / "warn.py"
        src.write_text('print("\\d+")\n', encoding="utf-8")
        args = ["demo", "--workspace", self.root]
        self.worker("import", "demo", src, "--workspace", self.root)
        analyzed = self.worker("analyze", *args)
        self.assertEqual(analyzed.stderr, "")
        drafted = self.worker("draft", *args, ok=False)
        self.assertTrue(drafted.stderr.startswith("line 1:"), drafted.stderr)
        self.assertIn("escape sequence", drafted.stderr)
        self.assertFalse((self.root / "artifacts/job-demo/draft").exists())


if __name__ == "__main__":
    unittest.main()
