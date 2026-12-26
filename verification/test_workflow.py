"""Tests for the unified offline Python workflow connecting inventory, translate, repair, and providers."""
from hashlib import sha256
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from providers import FakeProvider
from workflow import dumps_workflow_outcome, run_static_workflow


class WorkflowTests(unittest.TestCase):
    def test_supported_swap_args_and_determinism(self):
        src = (ROOT / "verification/fixtures/swap_args.py").read_bytes()
        provider = FakeProvider({"inventory_summary": {"summary": "Swaps two string args"}})
        first = run_static_workflow(src, job_id="swap-args", provider=provider)
        second = run_static_workflow(src, job_id="swap-args", provider=FakeProvider({"inventory_summary": {"summary": "Swaps two string args"}}))
        self.assertEqual(dumps_workflow_outcome(first), dumps_workflow_outcome(second))
        self.assertEqual(first["status"], "draft_ready")
        self.assertEqual(first["source_sha256"], sha256(src).hexdigest())
        self.assertEqual(first["contract"]["stdout"], "betaalpha\n")
        self.assertIsNone(first["diagnostic"])
        self.assertEqual(first["provider_summary"]["status"], "ok")
        self.assertEqual(first["provider_summary"]["summary"], "Swaps two string args")

    def test_unsupported_keyword_arg_returns_typed_diagnostic(self):
        src = (ROOT / "verification/fixtures/keyword_arg.py").read_bytes()
        outcome = run_static_workflow(src, job_id="keyword-arg")
        self.assertEqual(outcome["status"], "unsupported")
        self.assertIsNone(outcome["contract"])
        self.assertEqual(outcome["diagnostic"]["code"], "unsupported_construct")
        self.assertEqual(outcome["diagnostic"]["line"], 6)
        self.assertEqual(outcome["repair_decision"]["action"], "stop")
        self.assertEqual(outcome["repair_decision"]["stop_reason"], "unsupported_construct")
        self.assertIsNone(outcome["repair_decision"]["proposal"])

    def test_syntax_warning_returns_patch_proposal_without_mutating_source(self):
        src = b'print("\\d+")\n'
        before = bytes(src)
        outcome = run_static_workflow(src, job_id="warn-escape")
        self.assertEqual(src, before)
        self.assertEqual(outcome["status"], "unsupported")
        self.assertEqual(outcome["diagnostic"]["code"], "syntax_warning_escape")
        self.assertEqual(outcome["repair_decision"]["proposal"]["replacement"], 'print(r"\\d+")')
        self.assertTrue(outcome["repair_decision"]["proposal"]["requires_review"])

    def test_provider_failure_is_contained_and_redacted(self):
        src = (ROOT / "verification/fixtures/swap_args.py").read_bytes()
        failing = FakeProvider(fail_mode="timeout")
        outcome = run_static_workflow(src, job_id="swap-args", provider=failing)
        self.assertEqual(outcome["status"], "draft_ready")
        self.assertEqual(outcome["provider_summary"]["status"], "error")
        self.assertEqual(outcome["provider_summary"]["error_type"], "ProviderTimeout")


if __name__ == "__main__":
    unittest.main()
