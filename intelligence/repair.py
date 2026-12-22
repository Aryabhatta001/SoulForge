"""Diagnostic classification, minimal patch proposals, and bounded repair stopping rules."""
from dataclasses import dataclass
from hashlib import sha256
import json
import re
from typing import Literal

from providers.base import redact

DiagnosticCode = Literal[
    "unsupported_construct",
    "syntax_warning_escape",
    "syntax_error",
    "compile_error",
    "worker_timeout",
    "unknown",
]

StopReason = Literal[
    "repeated_diagnostic",
    "unsupported_construct",
    "budget_exhausted",
    "unverified_termination",
]

MAX_MESSAGE_CHARS = 240
_LINE_PREFIX_RE = re.compile(r"^\s*line\s+(\d+)\s*:\s*", re.IGNORECASE)
_UNSUPPORTED_MARKERS = (
    "wrong arguments",
    "unsupported ",
    "keyword",
    "format conversions",
    "expected print",
    "expected a single string return",
    "only the main guard",
    "duplicate or shadowed name",
    "encoding declarations",
    "translation limit",
)
_COMPILE_MARKERS = ("error[e", "cannot find", "mismatched types", "rustc")
_SYNTAX_MARKERS = ("syntaxerror", "invalid syntax", "unterminated")
_TIMEOUT_MARKERS = ("timed out", "timeout")
_NON_RAW_ESCAPE_RE = re.compile(r"""(?<![rRbBuUfF])(["'])(.*?)(\1)""")


@dataclass(frozen=True)
class Diagnostic:
    """Normalized, secret-redacted diagnostic record with a deterministic fingerprint."""

    code: DiagnosticCode
    line: int | None
    message: str
    retryable: bool
    fingerprint: str


@dataclass(frozen=True)
class PatchProposal:
    """Non-mutating, review-required minimal patch suggestion for a single line."""

    diagnostic_fingerprint: str
    line: int | None
    description: str
    original: str | None
    replacement: str | None
    requires_review: bool = True


@dataclass(frozen=True)
class RepairDecision:
    """Outcome of evaluating one diagnostic against the stopping rule."""

    action: Literal["retry", "stop"]
    stop_reason: StopReason | None
    diagnostic: Diagnostic
    attempts_used: int
    max_attempts: int
    proposal: PatchProposal | None


def _normalize_message(text: str) -> str:
    collapsed = " ".join(redact(text).split())
    if len(collapsed) > MAX_MESSAGE_CHARS:
        return collapsed[: MAX_MESSAGE_CHARS - 3] + "..."
    return collapsed


def _fingerprint(code: str, line: int | None, message: str) -> str:
    payload = json.dumps(
        {"code": code, "line": line, "message": message.lower()},
        sort_keys=True,
        separators=(",", ":"),
        ensure_ascii=True,
    )
    return sha256(payload.encode("utf-8")).hexdigest()


def classify_diagnostic(raw_message: str) -> Diagnostic:
    """Classify a raw translator, worker, or compiler diagnostic without leaking secrets."""
    if not isinstance(raw_message, str):
        raise ValueError("raw_message must be a string")

    line: int | None = None
    body = raw_message.strip()
    match = _LINE_PREFIX_RE.match(body)
    if match:
        parsed = int(match.group(1))
        if parsed >= 1:
            line = parsed
        body = body[match.end():]

    message = _normalize_message(body)
    lowered = message.lower()

    if "invalid escape sequence" in lowered or "syntaxwarning" in lowered:
        code: DiagnosticCode = "syntax_warning_escape"
        retryable = False
    elif any(marker in lowered for marker in _UNSUPPORTED_MARKERS):
        code = "unsupported_construct"
        retryable = False
    elif any(marker in lowered for marker in _SYNTAX_MARKERS):
        code = "syntax_error"
        retryable = False
    elif any(marker in lowered for marker in _TIMEOUT_MARKERS):
        code = "worker_timeout"
        retryable = True
    elif any(marker in lowered for marker in _COMPILE_MARKERS):
        code = "compile_error"
        retryable = True
    else:
        code = "unknown"
        retryable = False

    return Diagnostic(
        code=code,
        line=line,
        message=message,
        retryable=retryable,
        fingerprint=_fingerprint(code, line, message),
    )


def propose_patch(diagnostic: Diagnostic, source_text: str) -> PatchProposal | None:
    """Propose a minimal, human-reviewed patch only for unambiguous escape warnings."""
    if diagnostic.code != "syntax_warning_escape" or diagnostic.line is None:
        return None
    lines = source_text.splitlines()
    if diagnostic.line < 1 or diagnostic.line > len(lines):
        return None
    original = lines[diagnostic.line - 1]
    if "\\" not in original:
        return None

    replaced = False

    def _prefix_raw(match: re.Match[str]) -> str:
        nonlocal replaced
        if not replaced and "\\" in match.group(2):
            replaced = True
            return f"r{match.group(1)}{match.group(2)}{match.group(3)}"
        return match.group(0)

    replacement = _NON_RAW_ESCAPE_RE.sub(_prefix_raw, original)
    if not replaced or replacement == original:
        return None
    return PatchProposal(
        diagnostic_fingerprint=diagnostic.fingerprint,
        line=diagnostic.line,
        description="Prefix string literal with r to preserve backslash escapes without SyntaxWarning",
        original=original,
        replacement=replacement,
        requires_review=True,
    )


class RepairBudget:
    """Tracks committed repair attempts and enforces the 4-condition stopping rule."""

    def __init__(self, max_attempts: int = 3, repeat_limit: int = 2) -> None:
        if max_attempts < 1:
            raise ValueError("max_attempts must be >= 1")
        if repeat_limit < 2:
            raise ValueError("repeat_limit must be >= 2")
        self.max_attempts = max_attempts
        self.repeat_limit = repeat_limit
        self.attempts_used = 0
        self._seen: dict[str, int] = {}

    def evaluate(
        self,
        raw_message: str,
        *,
        source_text: str = "",
        termination_verified: bool = True,
    ) -> RepairDecision:
        """Evaluate a failure diagnostic and return a retry or stop decision."""
        diagnostic = classify_diagnostic(raw_message)
        self.attempts_used += 1
        self._seen[diagnostic.fingerprint] = self._seen.get(diagnostic.fingerprint, 0) + 1
        proposal = propose_patch(diagnostic, source_text) if source_text else None

        if not termination_verified:
            return RepairDecision(
                action="stop",
                stop_reason="unverified_termination",
                diagnostic=diagnostic,
                attempts_used=self.attempts_used,
                max_attempts=self.max_attempts,
                proposal=None,
            )

        if not diagnostic.retryable:
            return RepairDecision(
                action="stop",
                stop_reason="unsupported_construct",
                diagnostic=diagnostic,
                attempts_used=self.attempts_used,
                max_attempts=self.max_attempts,
                proposal=proposal,
            )

        if self._seen[diagnostic.fingerprint] >= self.repeat_limit:
            return RepairDecision(
                action="stop",
                stop_reason="repeated_diagnostic",
                diagnostic=diagnostic,
                attempts_used=self.attempts_used,
                max_attempts=self.max_attempts,
                proposal=proposal,
            )

        if self.attempts_used >= self.max_attempts:
            return RepairDecision(
                action="stop",
                stop_reason="budget_exhausted",
                diagnostic=diagnostic,
                attempts_used=self.attempts_used,
                max_attempts=self.max_attempts,
                proposal=proposal,
            )

        return RepairDecision(
            action="retry",
            stop_reason=None,
            diagnostic=diagnostic,
            attempts_used=self.attempts_used,
            max_attempts=self.max_attempts,
            proposal=proposal,
        )
