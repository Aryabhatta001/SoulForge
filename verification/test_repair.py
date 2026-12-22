"""Tests for diagnostic classification, patch proposals, and repair stopping rules."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from repair import RepairBudget, classify_diagnostic, propose_patch
from translate import Translator


class RepairTests(unittest.TestCase):
    def test_classification_codes_and_redaction(self):
        cases = [
            ("line 6: wrong arguments", "unsupported_construct", 6, False),
            (r"line 1: invalid escape sequence '\d'", "syntax_warning_escape", 1, False),
            ("line 2: invalid syntax", "syntax_error", 2, False),
            ("error[E0425]: cannot find value `x`", "compile_error", None, True),
            ("worker timed out after 45s", "worker_timeout", None, True),
            ("mystery failure api_key=topsecret token=tok123", "unknown", None, False),
        ]
        for raw, expected_code, expected_line, expected_retryable in cases:
            with self.subTest(raw=raw):
                diag = classify_diagnostic(raw)
                self.assertEqual(diag.code, expected_code)
                self.assertEqual(diag.line, expected_line)
                self.assertEqual(diag.retryable, expected_retryable)
                self.assertEqual(len(diag.fingerprint), 64)
                self.assertNotIn("topsecret", diag.message)
                self.assertNotIn("tok123", diag.message)

        # Same normalized diagnostic produces identical fingerprint.
        d1 = classify_diagnostic("line 3:   wrong   arguments")
        d2 = classify_diagnostic("line 3: wrong arguments")
        self.assertEqual(d1.fingerprint, d2.fingerprint)

    def test_propose_patch_only_for_escape_warning(self):
        diag = classify_diagnostic(r"line 1: invalid escape sequence '\d'")
        p1 = propose_patch(diag, 'print("\\d+")\n')
        self.assertIsNotNone(p1)
        self.assertTrue(p1.requires_review)
        self.assertEqual(p1.replacement, 'print(r"\\d+")')

        p2 = propose_patch(diag, 'print("ok", "\\d+")\n')
        self.assertIsNotNone(p2)
        self.assertEqual(p2.replacement, 'print("ok", r"\\d+")')

        kw_diag = classify_diagnostic("line 6: wrong arguments")
        self.assertIsNone(propose_patch(kw_diag, 'print(swap(first="a", second="b"))\n'))

    def test_stopping_rule_all_four_conditions(self):
        # 1. unsupported_construct stops after 1 attempt
        budget = RepairBudget(max_attempts=3, repeat_limit=2)
        d_unsup = budget.evaluate("line 6: wrong arguments")
        self.assertEqual(d_unsup.action, "stop")
        self.assertEqual(d_unsup.stop_reason, "unsupported_construct")
        self.assertEqual(d_unsup.attempts_used, 1)

        # 2. repeated_diagnostic stops on 2nd occurrence even with budget remaining
        budget = RepairBudget(max_attempts=5, repeat_limit=2)
        first = budget.evaluate("error[E0425]: cannot find value `x`")
        self.assertEqual(first.action, "retry")
        second = budget.evaluate("error[E0425]: cannot find value `x`")
        self.assertEqual(second.action, "stop")
        self.assertEqual(second.stop_reason, "repeated_diagnostic")
        self.assertEqual(second.attempts_used, 2)

        # 3. budget_exhausted stops when distinct retryable errors hit max_attempts
        budget = RepairBudget(max_attempts=2, repeat_limit=2)
        r1 = budget.evaluate("error[E0425]: cannot find value `a`")
        self.assertEqual(r1.action, "retry")
        r2 = budget.evaluate("error[E0308]: mismatched types")
        self.assertEqual(r2.action, "stop")
        self.assertEqual(r2.stop_reason, "budget_exhausted")
        self.assertEqual(r2.attempts_used, 2)

        # 4. unverified_termination stops immediately even on retryable error
        budget = RepairBudget(max_attempts=3, repeat_limit=2)
        term = budget.evaluate("worker timed out after 45s", termination_verified=False)
        self.assertEqual(term.action, "stop")
        self.assertEqual(term.stop_reason, "unverified_termination")
        self.assertIsNone(term.proposal)

    def test_integration_with_translator_errors(self):
        kw_src = (ROOT / "verification/fixtures/keyword_arg.py").read_bytes()
        with self.assertRaises(ValueError) as ctx:
            Translator().translate(kw_src)
        decision = RepairBudget().evaluate(str(ctx.exception), source_text=kw_src.decode("utf-8"))
        self.assertEqual(decision.action, "stop")
        self.assertEqual(decision.stop_reason, "unsupported_construct")
        self.assertEqual(decision.diagnostic.line, 6)
        self.assertIsNone(decision.proposal)

        warn_src = 'print("\\d+")\n'
        with self.assertRaises(ValueError) as ctx2:
            Translator().translate(warn_src.encode("utf-8"))
        decision2 = RepairBudget().evaluate(str(ctx2.exception), source_text=warn_src)
        self.assertEqual(decision2.action, "stop")
        self.assertEqual(decision2.diagnostic.code, "syntax_warning_escape")
        self.assertIsNotNone(decision2.proposal)
        self.assertEqual(decision2.proposal.replacement, 'print(r"\\d+")')

    def test_invalid_budget_parameters(self):
        with self.assertRaises(ValueError):
            RepairBudget(max_attempts=0)
        with self.assertRaises(ValueError):
            RepairBudget(repeat_limit=1)


if __name__ == "__main__":
    unittest.main()
