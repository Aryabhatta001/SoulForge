import json
import os
import subprocess
import sys
import tempfile
import unittest
import zipfile
from hashlib import sha256
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))
import pipeline
import worker
from translate import Translator


class Translation(unittest.TestCase):
    def test_greeting(self):
        rust, spec = Translator().translate((ROOT / "verification/greeting.py").read_bytes())
        self.assertEqual(spec["stdout"], "Hello, SoulForge!\n")
        self.assertEqual(spec["evidence"][0]["line"], 6)
        self.assertIn(b"fn function0", rust)
        self.assertEqual(spec["rust_sha256"], sha256(rust).hexdigest())

    def test_shared_behavior_contract(self):
        _, spec = Translator().translate((ROOT / "verification/greeting.py").read_bytes())
        self.assertEqual(spec, json.loads((ROOT / "schemas/contract.json").read_text()))

    def test_strings(self):
        program = r'''def surround(a, b):
    return "[" + a + b + "]"
print(surround("{}", "x"), 'a"b', "\u2764")
print()
'''
        rust, spec = Translator().translate(program.encode())
        self.assertEqual(spec["stdout"], '[{}x] a"b \u2764\n\n')
        self.assertIn(b"\\u{22}", rust)
        self.assertIn(b"\\u{2764}", rust)

    def test_reject(self):
        for item in [b'import os', b'print(open("x"))', b'print(1)', b'print("x", end="")',
                     b'def f(x): return f(x)\nprint(f("x"))', b'print(f"{1!r}")']:
            with self.subTest(item=item), self.assertRaisesRegex(ValueError, "line"):
                Translator().translate(item)

    def test_encoding(self):
        with self.assertRaisesRegex(ValueError, "encoding"):
            Translator().translate(b'# coding: latin-1\nprint("hello")')

    def test_syntax_warning_escape(self):
        with self.assertRaisesRegex(ValueError, r"^line 1:.*escape sequence"):
            Translator().translate(rb'print("\d+")')
        _, spec = Translator().translate(rb'print(r"\d+")')
        self.assertEqual(spec["stdout"], r"\d+" + "\n")
        self.assertEqual(spec["evidence"], [{"line": 1, "stdout": r"\d+" + "\n"}])

    def test_swap_args_fixture(self):
        source = (ROOT / "verification/fixtures/swap_args.py").read_bytes()
        _, spec = Translator().translate(source)
        self.assertEqual(spec["stdout"], "betaalpha\n")
        self.assertTrue(spec["stdout"].endswith("\n"))
        self.assertEqual(spec["evidence"], [{"line": 6, "stdout": "betaalpha\n"}])

    def test_keyword_arg_fixture_rejected(self):
        source = (ROOT / "verification/fixtures/keyword_arg.py").read_bytes()
        with self.assertRaisesRegex(ValueError, r"^line 6:"):
            Translator().translate(source)
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("projects", "artifacts"):
                (root / name).mkdir()
            fixture = str(ROOT / "verification/fixtures/keyword_arg.py")
            for action, extra in [("import", [fixture]), ("analyze", [])]:
                with patch.object(sys, "argv", ["worker", action, "kw", *extra, "--workspace", str(root)]):
                    worker.main()
            with patch.object(sys, "argv", ["worker", "draft", "kw", "--workspace", str(root)]):
                with self.assertRaisesRegex(SystemExit, r"^line 6:"):
                    worker.main()
            self.assertFalse((root / "artifacts/job-kw/draft").exists())

    def test_mismatch(self):
        with patch("pipeline.isolated", side_effect=[(b"a", 1), (b"b", 2)]):
            with self.assertRaisesRegex(ValueError, "differs"):
                pipeline.verify(b"", b"", b"a")

    def test_container_flags(self):
        with patch("subprocess.run", return_value=subprocess.CompletedProcess([], 0, b"x", b"")) as run:
            pipeline.isolated("image", ["command"], b"data")
            argv = run.call_args.args[0]
            for flag in ["--network=none", "--read-only", "--cap-drop=ALL", "--pull=never"]:
                self.assertIn(flag, argv)
            self.assertEqual(run.call_args.kwargs["timeout"], 45)


class EndToEnd(unittest.TestCase):
    def call(self, action, *extra):
        with patch.object(sys, "argv", ["worker", action, "demo", *extra, "--workspace", str(self.root)]):
            worker.main()

    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        for name in ("projects", "artifacts"):
            (self.root / name).mkdir()
        self.output = self.root / "artifacts/job-demo"
        self.call("import", str(ROOT / "verification/greeting.py"))
        self.call("analyze")
        self.call("draft")

    def test_approval_and_integrity(self):
        with self.assertRaisesRegex(SystemExit, "approve"):
            self.call("export")
        with self.assertRaisesRegex(SystemExit, "already exists"):
            self.call("draft")
        (self.output / "draft/src/main.rs").write_text("fn main(){}")
        with self.assertRaisesRegex(SystemExit, "differs"):
            self.call("export", "--approve")
        (self.root / "projects/job-demo/source.py").write_text("print('new')")
        with self.assertRaisesRegex(SystemExit, "changed"):
            self.call("verify", "--approve")
        self.assertFalse((self.output / "verified.zip").exists())

    def check_bundle(self):
        self.call("export", "--approve")
        with zipfile.ZipFile(self.output / "verified.zip") as archive:
            self.assertEqual(json.loads(archive.read("verification.json"))["status"], "passed")
            for name, digest in json.loads(archive.read("checksums.json")).items():
                self.assertEqual(sha256(archive.read(name)).hexdigest(), digest)
            self.assertNotIn("source.py", archive.namelist())

    def test_simulated_bundle(self):
        with patch("pipeline.isolated", return_value=(b"Hello, SoulForge!\n", 1)):
            self.check_bundle()
            with self.assertRaises(SystemExit):
                self.call("export", "--approve")

    @unittest.skipUnless(os.environ.get("SOULFORGE_CONTAINER_TEST") == "1", "Docker opt-in")
    def test_real_bundle(self):
        self.check_bundle()


if __name__ == "__main__":
    unittest.main()
