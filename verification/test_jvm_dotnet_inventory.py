"""Tests for static Java and C# source analyzers (roadmap 0.7)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from jvm_dotnet_inventory import analyze_csharp_source, analyze_java_source


class JvmDotnetInventoryTests(unittest.TestCase):
    def test_java_adapter(self):
        src = b"""package com.example.app;
import java.nio.file.Files;
import com.google.gson.Gson;

public class Main {
    public static void main(String[] args) {
        Files.readString(null);
        System.getenv("HOME");
    }
    private native void jniCall();
}
"""
        report = analyze_java_source(src, module_id="Main.java")
        self.assertEqual(report["package"], "com.example.app")
        self.assertEqual([u["module"] for u in report["unsupported_libraries"]], ["com.google.gson.Gson"])
        self.assertTrue(any(s["kind"] == "class" and s["name"] == "Main" for s in report["symbols"]))
        self.assertTrue(any(s["kind"] == "method" and s["name"] == "main" for s in report["symbols"]))
        self.assertEqual({s["category"] for s in report["side_effects"]}, {"file", "environment"})
        self.assertTrue(any("JNI" in u["reason"] for u in report["unknowns"]))

    def test_csharp_adapter(self):
        src = b"""using System;
using System.IO;
using Newtonsoft.Json;

namespace Example.App;

public class Worker {
    [DllImport("kernel32.dll")]
    public static extern bool Beep(uint freq, uint dur);

    public async Task RunAsync() {
        File.ReadAllText("a.txt");
        Environment.GetEnvironmentVariable("KEY");
    }
}
"""
        report = analyze_csharp_source(src, module_id="Worker.cs")
        self.assertEqual(report["namespace"], "Example.App")
        self.assertEqual([u["module"] for u in report["unsupported_libraries"]], ["Newtonsoft.Json"])
        self.assertTrue(any(s["kind"] == "class" and s["name"] == "Worker" for s in report["symbols"]))
        self.assertTrue(any(s["kind"] == "method" and s["name"] == "RunAsync" for s in report["symbols"]))
        self.assertEqual({s["category"] for s in report["side_effects"]}, {"file", "environment"})
        self.assertTrue(any("DllImport" in u["reason"] for u in report["unknowns"]))


if __name__ == "__main__":
    unittest.main()
