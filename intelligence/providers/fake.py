"""Deterministic offline fake provider for testing and local development."""
import copy
import json
from typing import Any

from .base import (
    BudgetExceeded,
    Budgets,
    Provider,
    ProviderError,
    ProviderResult,
    ProviderTimeout,
    SchemaViolation,
    hash_value,
    validate_schema,
)


class FakeProvider(Provider):
    """Returns canned outputs by task_type with configurable failure modes."""

    def __init__(
        self,
        responses: dict[str, Any] | None = None,
        *,
        model_id: str = "fake-deterministic-v1",
        prompt_version: str = "1",
        fail_mode: str | None = None,
        prompt_tokens: int = 10,
        completion_tokens: int = 5,
        elapsed_seconds: float = 0.01,
    ) -> None:
        self._responses = copy.deepcopy(responses) if responses is not None else {}
        self.model_id = model_id
        self.prompt_version = prompt_version
        self.fail_mode = fail_mode
        self.prompt_tokens = prompt_tokens
        self.completion_tokens = completion_tokens
        self.elapsed_seconds = elapsed_seconds
        self.calls = 0

    def run(
        self,
        task_type: str,
        context: dict[str, Any],
        output_schema: dict[str, Any],
        budgets: Budgets,
    ) -> ProviderResult:
        if not isinstance(context, dict):
            raise ProviderError("context must be a dict")
        if not isinstance(output_schema, dict):
            raise ProviderError("output_schema must be a dict")

        self.calls += 1
        if self.calls > budgets.max_calls:
            raise BudgetExceeded(
                f"call budget exceeded: {self.calls} > {budgets.max_calls}"
            )

        if self.fail_mode == "timeout":
            raise ProviderTimeout(f"task {task_type} timed out after {budgets.max_seconds}s")

        if self.fail_mode == "over_budget":
            needed = budgets.max_tokens + 1
            raise BudgetExceeded(f"token budget exceeded: {needed} > {budgets.max_tokens}")

        if self.fail_mode == "malformed_json":
            raw = '{"broken": '
            try:
                json.loads(raw)
            except json.JSONDecodeError as exc:
                raise ProviderError(f"malformed JSON from provider: {exc.msg}") from exc

        if self.fail_mode == "schema_violation":
            output: Any = {"unexpected_field": True}
            validate_schema(output, output_schema)
            raise SchemaViolation("output violated schema")

        if task_type not in self._responses:
            raise ProviderError(f"no canned response for task_type {task_type!r}")

        if self.elapsed_seconds > budgets.max_seconds:
            raise ProviderTimeout(
                f"elapsed time {self.elapsed_seconds}s exceeded max_seconds {budgets.max_seconds}s"
            )

        total_tokens = self.prompt_tokens + self.completion_tokens
        if total_tokens > budgets.max_tokens:
            raise BudgetExceeded(
                f"token budget exceeded: {total_tokens} > {budgets.max_tokens}"
            )

        raw_output = json.dumps(self._responses[task_type])
        try:
            parsed = json.loads(raw_output)
        except json.JSONDecodeError as exc:
            raise ProviderError(f"malformed JSON from provider: {exc.msg}") from exc

        validate_schema(parsed, output_schema)

        input_hash = hash_value(
            {
                "task_type": task_type,
                "context": context,
                "output_schema": output_schema,
                "prompt_version": self.prompt_version,
            }
        )
        output_hash = hash_value(parsed)

        return ProviderResult(
            output=copy.deepcopy(parsed),
            model_id=self.model_id,
            prompt_version=self.prompt_version,
            input_hash=input_hash,
            output_hash=output_hash,
            elapsed_seconds=self.elapsed_seconds,
            prompt_tokens=self.prompt_tokens,
            completion_tokens=self.completion_tokens,
        )
