"""Tests for the intelligence provider interface, validator, redaction, and fake provider."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "intelligence"))

from providers import (
    BudgetExceeded,
    Budgets,
    FakeProvider,
    Provider,
    ProviderError,
    ProviderResult,
    ProviderTimeout,
    SchemaViolation,
    hash_value,
    redact,
    validate_schema,
)


SCHEMA = {
    "type": "object",
    "required": ["summary", "tags"],
    "properties": {
        "summary": {"type": "string"},
        "risk": {"type": "string", "enum": ["low", "medium", "high"]},
        "count": {"type": "integer"},
        "tags": {"type": "array", "items": {"type": "string"}},
    },
}


class ProviderTests(unittest.TestCase):
    def setUp(self):
        self.budgets = Budgets(max_tokens=100, max_seconds=5.0, max_calls=3)
        self.context = {"job_id": "demo", "lines": 12}
        self.canned = {
            "summarize": {
                "summary": "Reads input and prints output",
                "risk": "low",
                "count": 2,
                "tags": ["cli", "io"],
            }
        }

    def test_success_and_audit_fields(self):
        provider = FakeProvider(self.canned, prompt_version="2")
        self.assertIsInstance(provider, Provider)
        result = provider.run("summarize", self.context, SCHEMA, self.budgets)
        self.assertIsInstance(result, ProviderResult)
        self.assertEqual(result.output, self.canned["summarize"])
        self.assertEqual(result.model_id, "fake-deterministic-v1")
        self.assertEqual(result.prompt_version, "2")
        self.assertEqual(result.prompt_tokens, 10)
        self.assertEqual(result.completion_tokens, 5)
        self.assertEqual(result.total_tokens, 15)
        self.assertEqual(result.elapsed_seconds, 0.01)
        expected_input_hash = hash_value(
            {
                "task_type": "summarize",
                "context": self.context,
                "output_schema": SCHEMA,
                "prompt_version": "2",
            }
        )
        self.assertEqual(result.input_hash, expected_input_hash)
        self.assertEqual(result.output_hash, hash_value(result.output))

        # Mutating returned output must not alter subsequent deterministic calls.
        result.output["tags"].append("mutated")
        second = provider.run("summarize", self.context, SCHEMA, self.budgets)
        self.assertEqual(second.output, self.canned["summarize"])
        self.assertEqual(second.input_hash, result.input_hash)
        self.assertEqual(second.output_hash, result.output_hash)

    def test_unknown_task_type(self):
        provider = FakeProvider(self.canned)
        with self.assertRaises(ProviderError):
            provider.run("missing", self.context, SCHEMA, self.budgets)

    def test_failure_modes(self):
        for mode, error_type in [
            ("timeout", ProviderTimeout),
            ("malformed_json", ProviderError),
            ("over_budget", BudgetExceeded),
            ("schema_violation", SchemaViolation),
        ]:
            with self.subTest(mode=mode):
                provider = FakeProvider(self.canned, fail_mode=mode)
                with self.assertRaises(error_type):
                    provider.run("summarize", self.context, SCHEMA, self.budgets)

    def test_budget_enforcement(self):
        # max_calls
        provider = FakeProvider(self.canned)
        one_call = Budgets(max_tokens=100, max_seconds=5.0, max_calls=1)
        provider.run("summarize", self.context, SCHEMA, one_call)
        with self.assertRaises(BudgetExceeded):
            provider.run("summarize", self.context, SCHEMA, one_call)

        # max_tokens
        tok_provider = FakeProvider(self.canned, prompt_tokens=60, completion_tokens=50)
        with self.assertRaises(BudgetExceeded):
            tok_provider.run("summarize", self.context, SCHEMA, self.budgets)

        # max_seconds
        slow_provider = FakeProvider(self.canned, elapsed_seconds=10.0)
        with self.assertRaises(ProviderTimeout):
            slow_provider.run("summarize", self.context, SCHEMA, self.budgets)

        # negative budget
        with self.assertRaises(ProviderError):
            Budgets(max_tokens=-1, max_seconds=1.0, max_calls=1)

    def test_schema_validator(self):
        validate_schema(self.canned["summarize"], SCHEMA)

        invalid_cases = [
            ("missing required", {"summary": "ok"}),
            ("extra field", {"summary": "ok", "tags": [], "extra": 1}),
            ("bad enum", {"summary": "ok", "tags": [], "risk": "critical"}),
            ("wrong item type", {"summary": "ok", "tags": [123]}),
            ("bool as integer", {"summary": "ok", "tags": [], "count": True}),
            ("wrong root type", ["not", "an", "object"]),
        ]
        for label, payload in invalid_cases:
            with self.subTest(case=label):
                with self.assertRaises(SchemaViolation):
                    validate_schema(payload, SCHEMA)

        with self.assertRaises(SchemaViolation):
            validate_schema("x", {"type": "unknown"})

    def test_redaction(self):
        sample = (
            "api_key=abc123 TOKEN='tok_xyz' "
            'client_secret="sec_val" password=hunter2 safe=ok'
        )
        cleaned = redact(sample)
        for secret in ("abc123", "tok_xyz", "sec_val", "hunter2"):
            self.assertNotIn(secret, cleaned)
        self.assertIn("api_key=[REDACTED]", cleaned)
        self.assertIn("TOKEN=[REDACTED]", cleaned)
        self.assertIn("client_secret=[REDACTED]", cleaned)
        self.assertIn("password=[REDACTED]", cleaned)
        self.assertIn("safe=ok", cleaned)

        error = ProviderError("failed with api_key=supersecret token=xyz999")
        self.assertNotIn("supersecret", str(error))
        self.assertNotIn("xyz999", str(error))
        self.assertIn("[REDACTED]", str(error))


if __name__ == "__main__":
    unittest.main()
