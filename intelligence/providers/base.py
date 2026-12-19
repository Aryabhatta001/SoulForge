"""Provider interface, typed errors, schema validation, and secret redaction."""
from abc import ABC, abstractmethod
from dataclasses import dataclass
from hashlib import sha256
import json
import re
from typing import Any


_SECRET_PAIR_RE = re.compile(
    r"(?i)\b([a-z0-9_]*(?:key|token|secret|password)[a-z0-9_]*)\s*=\s*(\"[^\"]*\"|'[^']*'|[^\s,;}\]]+)"
)


def redact(text: str) -> str:
    """Redact key=value pairs whose names contain key, token, secret, or password."""
    return _SECRET_PAIR_RE.sub(lambda m: f"{m.group(1)}=[REDACTED]", text)


def canonical_json(value: Any) -> str:
    """Serialize a value deterministically for hashing and auditing."""
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True)


def hash_value(value: Any) -> str:
    """Return the lowercase hex SHA-256 of the canonical JSON representation."""
    return sha256(canonical_json(value).encode("utf-8")).hexdigest()


class ProviderError(Exception):
    """Base error for provider failures. Messages are always redacted."""

    def __init__(self, message: str) -> None:
        super().__init__(redact(message))


class BudgetExceeded(ProviderError):
    """Raised when a call exceeds max_calls, max_tokens, or max_seconds."""


class SchemaViolation(ProviderError):
    """Raised when provider output does not satisfy the declared output schema."""


class ProviderTimeout(ProviderError):
    """Raised when a provider call exceeds the allowed time or times out."""


@dataclass(frozen=True)
class Budgets:
    """Per-session and per-call execution limits for a provider."""

    max_tokens: int
    max_seconds: float
    max_calls: int

    def __post_init__(self) -> None:
        if self.max_tokens < 0 or self.max_seconds < 0 or self.max_calls < 0:
            raise ProviderError("budgets must be non-negative")


@dataclass(frozen=True)
class ProviderResult:
    """Validated, auditable result returned by a Provider."""

    output: Any
    model_id: str
    prompt_version: str
    input_hash: str
    output_hash: str
    elapsed_seconds: float
    prompt_tokens: int
    completion_tokens: int

    @property
    def total_tokens(self) -> int:
        return self.prompt_tokens + self.completion_tokens


def _matches_type(value: Any, expected: str) -> bool:
    if expected == "object":
        return isinstance(value, dict)
    if expected == "array":
        return isinstance(value, list)
    if expected == "string":
        return isinstance(value, str)
    if expected == "boolean":
        return isinstance(value, bool)
    if expected == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if expected == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    if expected == "null":
        return value is None
    raise SchemaViolation(f"unsupported schema type: {expected!r}")


def validate_schema(value: Any, schema: dict[str, Any], path: str = "$") -> None:
    """Validate value against a strict JSON Schema subset.

    Supported keywords: type, required, enum, properties, items.
    Extra fields on objects with declared properties are rejected.
    """
    if not isinstance(schema, dict):
        raise SchemaViolation(f"{path}: schema must be an object")

    if "enum" in schema:
        if not any(value == option and type(value) is type(option) for option in schema["enum"]):
            raise SchemaViolation(f"{path}: value not in allowed enum")

    if "type" in schema:
        expected = schema["type"]
        if not isinstance(expected, str) or not _matches_type(value, expected):
            raise SchemaViolation(f"{path}: expected type {expected!r}")

    if isinstance(value, dict):
        properties = schema.get("properties")
        required = schema.get("required", [])
        if required:
            for key in required:
                if key not in value:
                    raise SchemaViolation(f"{path}: missing required field {key!r}")
        if properties is not None:
            if not isinstance(properties, dict):
                raise SchemaViolation(f"{path}: properties must be an object")
            extra = sorted(set(value.keys()) - set(properties.keys()))
            if extra:
                raise SchemaViolation(f"{path}: unexpected field(s) {extra}")
            for key, subschema in properties.items():
                if key in value:
                    validate_schema(value[key], subschema, f"{path}.{key}")

    if isinstance(value, list) and "items" in schema:
        item_schema = schema["items"]
        for index, item in enumerate(value):
            validate_schema(item, item_schema, f"{path}[{index}]")


class Provider(ABC):
    """Abstract interface for structured, budgeted intelligence providers."""

    @abstractmethod
    def run(
        self,
        task_type: str,
        context: dict[str, Any],
        output_schema: dict[str, Any],
        budgets: Budgets,
    ) -> ProviderResult:
        """Execute a structured task and return a validated ProviderResult."""
