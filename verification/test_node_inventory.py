"""Tests for static JavaScript / Node.js analyzer (roadmap 0.3)."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from node_inventory import LIMIT, analyze_node_source, dumps_node_report


class NodeInventoryTests(unittest.TestCase):
    def test_imports_promises_events_errors_and_unsupported(self):
        src = b"""// import fake from 'ignored'
import fs from 'node:fs';
const path = require('path');
const axios = require('axios');
const nativeAddon = require('./build/addon.node');
const mod = require(dynamicName);
const dyn = import('chalk');
import { EventEmitter } from 'events';

async function load(url) {
  try {
    const res = await fetch(url);
    return res.text().then((t) => t);
  } catch (err) {
    throw new Error('fail');
  }
}
const em = new EventEmitter();
em.on('done', () => {});
em.emit('done');
process.on('uncaughtException', () => {});
eval('1+1');
fs.readFileSync(path.join(process.env.HOME, 'a'));
"""
        report = analyze_node_source(src, module_id="app.js")
        self.assertEqual(dumps_node_report(report), dumps_node_report(analyze_node_source(src, module_id="app.js")))

        # Commented import must be ignored.
        mods = {(i["module"], i["classification"]) for i in report["imports"]}
        self.assertNotIn(("ignored", "npm_package"), mods)
        self.assertIn(("node:fs", "node_builtin"), mods)
        self.assertIn(("path", "node_builtin"), mods)
        self.assertIn(("axios", "npm_package"), mods)
        self.assertIn(("./build/addon.node", "native_addon"), mods)
        self.assertIn(("events", "node_builtin"), mods)

        # Unsupported npm & native addon dependencies flagged.
        unsup = {(u["module"], u["classification"]) for u in report["unsupported_dependencies"]}
        self.assertEqual(unsup, {("axios", "npm_package"), ("./build/addon.node", "native_addon"), ("chalk", "npm_package")})

        # Promises, events, errors, side effects detected.
        self.assertTrue({p["kind"] for p in report["promises"]} >= {"async_function", "await", "promise_chain"})
        self.assertTrue({e["kind"] for e in report["events"]} >= {"emitter_class", "listener", "emit"})
        self.assertTrue({e["kind"] for e in report["errors"]} >= {"try_block", "catch_block", "throw_statement", "process_error_hook"})
        self.assertTrue({s["category"] for s in report["side_effects"]} >= {"file", "network", "environment", "eval_exec"})
        self.assertTrue(any("dynamic require" in u["reason"] for u in report["unknowns"]))
        self.assertTrue(any("eval" in u["reason"] for u in report["unknowns"]))

    def test_size_limit(self):
        with self.assertRaisesRegex(ValueError, "exceeds"):
            analyze_node_source(b"a" * (LIMIT + 1), module_id="big.js")


if __name__ == "__main__":
    unittest.main()
