"""Regression tests over the licensed Node, Java, C#, and C/C++ fixtures (0.3, 0.7, 0.8)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIXTURES = ROOT / "verification/fixtures"
sys.path.insert(0, str(ROOT / "intelligence"))

from cpp_inventory import analyze_cpp_source
from jvm_dotnet_inventory import analyze_csharp_source, analyze_java_source
from node_inventory import analyze_node_file


class AdapterFixtureTests(unittest.TestCase):
    def test_node_fixtures(self):
        cli = analyze_node_file(FIXTURES / "node/cli_args.js")
        self.assertEqual(cli["unsupported_dependencies"], [])
        self.assertTrue({s["category"] for s in cli["side_effects"]} >= {"file", "environment"})

        async_mod = analyze_node_file(FIXTURES / "node/async_events.mjs")
        self.assertTrue({p["kind"] for p in async_mod["promises"]} >= {"async_function", "await"})
        self.assertTrue({e["kind"] for e in async_mod["events"]} >= {"emitter_class", "listener", "emit"})
        self.assertTrue({e["kind"] for e in async_mod["errors"]} >= {"try_block", "catch_block", "throw_statement"})

        addon = analyze_node_file(FIXTURES / "node/unsupported_addon.cjs")
        unsup = {(u["module"], u["classification"]) for u in addon["unsupported_dependencies"]}
        self.assertEqual(unsup, {("axios", "npm_package"), ("./build/binding.node", "native_addon")})

    def test_java_and_csharp_fixtures(self):
        java = analyze_java_source((FIXTURES / "java/SampleApp.java").read_bytes(), module_id="SampleApp.java")
        self.assertEqual(java["package"], "com.soulforge.fixture")
        self.assertEqual([u["module"] for u in java["unsupported_libraries"]], ["com.google.gson.Gson"])
        self.assertTrue(any("JNI" in u["reason"] for u in java["unknowns"]))

        cs = analyze_csharp_source((FIXTURES / "csharp/SampleWorker.cs").read_bytes(), module_id="SampleWorker.cs")
        self.assertEqual(cs["namespace"], "SoulForge.Fixture")
        self.assertEqual([u["module"] for u in cs["unsupported_libraries"]], ["Newtonsoft.Json"])
        self.assertTrue(any("DllImport" in u["reason"] for u in cs["unknowns"]))

    def test_cpp_fixture(self):
        cpp = analyze_cpp_source((FIXTURES / "cpp/bridge.cpp").read_bytes(), module_id="bridge.cpp")
        self.assertEqual(len(cpp["abi_boundaries"]), 1)
        self.assertEqual([(i["header"], i["classification"]) for i in cpp["includes"]], [("stdint.h", "system"), ("bridge.h", "local")])
        self.assertTrue(any(r["category"] == "unsafe_string_api" for r in cpp["semantic_risks"]))


if __name__ == "__main__":
    unittest.main()
