"""Tests for static C/C++ boundary and semantic-risk scanner (roadmap 0.8)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from cpp_inventory import analyze_cpp_source


class CppInventoryTests(unittest.TestCase):
    def test_includes_abi_symbols_and_risks(self):
        src = b"""#include <stdio.h>
#include "local.h"

extern "C" {
struct Buffer {
    char* data;
};
int copy_item(char* dst, const char* src) {
    void* raw = malloc(64);
    strcpy(dst, src);
    int* p = reinterpret_cast<int*>(raw);
    free(raw);
    return *p;
}
}
"""
        report = analyze_cpp_source(src, module_id="bridge.cpp")
        self.assertEqual(
            [(i["header"], i["classification"]) for i in report["includes"]],
            [("stdio.h", "system"), ("local.h", "local")],
        )
        self.assertEqual(len(report["abi_boundaries"]), 1)
        self.assertTrue(any(s["kind"] == "struct" and s["name"] == "Buffer" for s in report["symbols"]))
        self.assertTrue(any(s["kind"] == "function" and s["name"] == "copy_item" for s in report["symbols"]))
        cats = {r["category"] for r in report["semantic_risks"]}
        self.assertEqual(cats, {"manual_memory", "unsafe_string_api", "raw_cast"})
        self.assertTrue(len(report["unknowns"]) >= 3)


if __name__ == "__main__":
    unittest.main()
