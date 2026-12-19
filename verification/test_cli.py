"""Native CLI lifecycle and Python-worker interoperability. Build the CLI first."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from hashlib import sha256
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CLI = Path(os.environ.get("SOULFORGE_CLI", ROOT / "target/debug" /
                          ("soulforge.exe" if os.name == "nt" else "soulforge"))).resolve()


class Lifecycle(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        if not CLI.is_file():
            raise RuntimeError("Build the native CLI with cargo build --workspace --locked first")

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.workspace = self.root / "workspace"
        self.source = self.root / "input.py"
        shutil.copyfile(ROOT / "verification/greeting.py", self.source)
        self.cli("init", self.workspace)

    def cli(self, *arguments, ok=True):
        result = subprocess.run([CLI, *map(str, arguments)], cwd=ROOT,
                                capture_output=True, text=True, encoding="utf-8")
        if ok:
            self.assertEqual(result.returncode, 0, result.stderr)
        else:
            self.assertNotEqual(result.returncode, 0, result.stdout)
        return result

    def command(self, action, *extra, ok=True, job="demo"):
        return self.cli(action, job, *extra, "--workspace", self.workspace, ok=ok)

    def status(self):
        return json.loads(self.command("status", "--json").stdout)

    def events(self):
        return json.loads(self.command("events").stdout)

    def prepare(self):
        self.command("import", self.source)
        self.command("analyze")
        self.command("draft")

    def test_analysis_and_ir_survive_separate_cli_processes(self):
        self.command("import", self.source)
        self.assertEqual(self.status()["state"], "imported")
        self.command("analyze")
        self.assertEqual(self.status()["state"], "analyzed")
        ir = json.loads(self.command("ir").stdout)
        self.assertEqual(ir["symbols"][0], {"id": 0, "kind": "FunctionDef", "name": "greet", "line": 1})
        self.assertEqual(ir["source"]["sha256"], sha256(self.source.read_bytes()).hexdigest())
        self.command("draft")
        self.assertEqual(self.status()["state"], "drafted")
        self.assertEqual([entry["event"]["type"] for entry in self.events()],
                         ["imported", "started", "succeeded", "started", "succeeded"])

    def test_copied_source_is_preserved_and_tampering_blocks_actions(self):
        self.command("import", self.source)
        original = self.source.read_bytes()
        self.source.write_text("print('external change')", encoding="utf-8")
        self.assertEqual(self.status()["source"]["sha256"], sha256(original).hexdigest())
        copied = self.workspace / "projects/job-demo/source.py"
        self.assertEqual(copied.read_bytes(), original)
        copied.write_text("print('tampered')", encoding="utf-8")
        self.assertIn("source changed", self.command("analyze", ok=False).stderr)
        self.assertEqual(len(self.events()), 1)
        self.assertFalse((self.workspace / "artifacts/job-demo").exists())

    def test_worker_failure_is_recorded_without_claiming_a_draft(self):
        self.source.write_text("print(1)\n", encoding="utf-8")
        self.command("import", self.source)
        self.command("analyze")
        result = self.command("draft", ok=False)
        self.assertIn("unsupported", result.stderr)
        status = self.status()
        self.assertEqual(status["state"], "analyzed")
        self.assertIsNone(status["active_action"])
        self.assertIn("unsupported", status["last_error"])
        self.assertEqual(self.events()[-1]["event"]["type"], "failed")
        self.assertFalse((self.workspace / "artifacts/job-demo/draft").exists())

    def test_repeat_analysis_and_missing_approval_leave_state_unchanged(self):
        self.prepare()
        before = self.events()
        self.command("analyze", ok=False)
        self.command("verify", ok=False)
        self.command("export", ok=False)
        self.assertEqual(self.events(), before)
        self.assertEqual(self.status()["state"], "drafted")

    def test_lock_blocks_a_writer_without_blocking_status(self):
        self.command("import", self.source)
        lock = self.workspace / "projects/job-demo/.soulforge/lock"
        lock.write_text("another writer", encoding="utf-8")
        self.assertEqual(self.status()["state"], "imported")
        self.assertIn("locked", self.command("analyze", ok=False).stderr)
        lock.unlink()
        self.command("analyze")
        self.assertEqual(self.status()["state"], "analyzed")

    def test_legacy_adoption_does_not_trust_an_existing_archive(self):
        for action, extra in [("import", [self.source]), ("analyze", []), ("draft", [])]:
            result = subprocess.run([sys.executable, "-I", ROOT / "intelligence/worker.py",
                                     action, "demo", *extra, "--workspace", self.workspace],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
        archive = self.workspace / "artifacts/job-demo/verified.zip"
        archive.write_bytes(b"untrusted old archive")
        self.command("track")
        status = self.status()
        self.assertEqual(status["state"], "drafted")
        self.assertIsNone(status["verification"])
        self.assertEqual(self.events()[0]["event"]["type"], "adopted")
        self.command("track", ok=False)
        self.command("export", "--approve", ok=False)
        self.assertEqual(archive.read_bytes(), b"untrusted old archive")

    def test_legacy_jobs_are_adopted_before_a_worker_action(self):
        for action, extra in [("import", [self.source]), ("analyze", [])]:
            result = subprocess.run([sys.executable, "-I", ROOT / "intelligence/worker.py",
                                     action, "demo", *extra, "--workspace", self.workspace],
                                    capture_output=True, text=True)
            self.assertEqual(result.returncode, 0, result.stderr)
        self.command("draft")
        self.assertEqual(self.status()["state"], "drafted")
        self.assertEqual(self.events()[0]["event"]["type"], "adopted")

    def test_missing_committed_events_are_rejected(self):
        self.command("import", self.source)
        self.command("analyze")
        (self.workspace / "projects/job-demo/.soulforge/events/00000002.json").unlink()
        self.assertIn("contiguous", self.command("status", ok=False).stderr)
        self.command("events", ok=False)

    def test_unicode_workspace_paths_and_string_contracts(self):
        self.workspace = self.root / "\u5de5\u4f5c"
        self.cli("init", self.workspace)
        self.source.write_text('print("\u0928\u092e\u0938\u094d\u0924\u0947")\n', encoding="utf-8")
        self.prepare()
        contract = json.loads((self.workspace / "artifacts/job-demo/draft/contract.json").read_text())
        self.assertEqual(contract["stdout"], "\u0928\u092e\u0938\u094d\u0924\u0947\n")
        self.assertEqual(self.status()["state"], "drafted")

    @unittest.skipUnless(os.environ.get("SOULFORGE_CONTAINER_TEST") == "1", "Docker opt-in")
    def test_live_verify_export_and_persisted_evidence(self):
        self.prepare()
        report = json.loads(self.command("verify", "--approve").stdout)
        self.assertEqual(report["status"], "passed")
        self.assertEqual(self.status()["state"], "verified")
        self.assertEqual(self.status()["verification"], report)
        self.command("export", "--approve")
        status = self.status()
        self.assertEqual(status["state"], "exported")
        self.assertEqual(status["revision"], 9)
        archive_path = self.workspace / "artifacts/job-demo/verified.zip"
        with zipfile.ZipFile(archive_path) as archive:
            self.assertEqual(json.loads(archive.read("verification.json"))["status"], "passed")
            for name, digest in json.loads(archive.read("checksums.json")).items():
                self.assertEqual(sha256(archive.read(name)).hexdigest(), digest)
        recorded_archive = next(artifact for artifact in status["artifacts"] if artifact["kind"] == "archive")
        self.assertEqual(recorded_archive["sha256"], sha256(archive_path.read_bytes()).hexdigest())
        events = self.events()
        self.assertEqual([entry["sequence"] for entry in events], list(range(1, 10)))


if __name__ == "__main__":
    unittest.main()
