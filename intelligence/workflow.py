"""Unified offline workflow connecting inventory v2, translation, repair, and providers."""
from dataclasses import asdict
from hashlib import sha256
import json
from typing import Any

from inventory import build_inventory, dumps_inventory
from providers.base import Budgets, Provider, ProviderError, redact
from repair import RepairBudget
from translate import Translator

SCHEMA_VERSION = "1"


def run_static_workflow(
    data: bytes,
    *,
    job_id: str,
    provider: Provider | None = None,
    budgets: Budgets | None = None,
    repair_budget: RepairBudget | None = None,
    python_version: str | None = None,
) -> dict[str, Any]:
    """Run inventory v2 + translation + bounded diagnostic classification without mutating input bytes.

    Never executes the supplied source and never touches the network.
    """
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("source data must be bytes")
    raw = bytes(data)
    source_sha256 = sha256(raw).hexdigest()

    inv = build_inventory(raw, job_id, python_version=python_version)
    inv_bytes = dumps_inventory(inv).encode("utf-8")
    inventory_sha256 = sha256(inv_bytes).hexdigest()

    rb = repair_budget or RepairBudget(max_attempts=3, repeat_limit=2)
    source_text = raw.decode("utf-8-sig")

    provider_summary: dict[str, Any] | None = None
    if provider is not None:
        call_budgets = budgets or Budgets(max_tokens=2048, max_seconds=10.0, max_calls=1)
        summary_schema = {
            "type": "object",
            "required": ["summary"],
            "properties": {"summary": {"type": "string"}},
        }
        try:
            res = provider.run(
                "inventory_summary",
                {"job_id": job_id, "source_sha256": source_sha256, "unknown_count": len(inv["unknowns"])},
                summary_schema,
                call_budgets,
            )
            provider_summary = {
                "status": "ok",
                "model_id": res.model_id,
                "prompt_version": res.prompt_version,
                "input_hash": res.input_hash,
                "output_hash": res.output_hash,
                "summary": redact(str(res.output["summary"])),
                "total_tokens": res.total_tokens,
            }
        except ProviderError as exc:
            provider_summary = {
                "status": "error",
                "error_type": type(exc).__name__,
                "message": redact(str(exc)),
            }

    try:
        rust_bytes, contract = Translator().translate(raw)
        return {
            "version": SCHEMA_VERSION,
            "job_id": job_id,
            "status": "draft_ready",
            "source_sha256": source_sha256,
            "inventory_sha256": inventory_sha256,
            "rust_sha256": sha256(rust_bytes).hexdigest(),
            "contract": contract,
            "diagnostic": None,
            "repair_decision": None,
            "unknowns": inv["unknowns"],
            "provider_summary": provider_summary,
        }
    except (ValueError, SyntaxError) as exc:
        decision = rb.evaluate(str(exc), source_text=source_text, termination_verified=True)
        proposal = asdict(decision.proposal) if decision.proposal is not None else None
        status = (
            "unsupported"
            if decision.diagnostic.code in ("unsupported_construct", "syntax_warning_escape")
            else "error"
        )
        return {
            "version": SCHEMA_VERSION,
            "job_id": job_id,
            "status": status,
            "source_sha256": source_sha256,
            "inventory_sha256": inventory_sha256,
            "rust_sha256": None,
            "contract": None,
            "diagnostic": asdict(decision.diagnostic),
            "repair_decision": {
                "action": decision.action,
                "stop_reason": decision.stop_reason,
                "attempts_used": decision.attempts_used,
                "max_attempts": decision.max_attempts,
                "proposal": proposal,
            },
            "unknowns": inv["unknowns"],
            "provider_summary": provider_summary,
        }


def dumps_workflow_outcome(outcome: dict[str, Any]) -> str:
    """Serialize a workflow outcome deterministically with LF line endings."""
    return json.dumps(outcome, indent=2, ensure_ascii=False) + "\n"
