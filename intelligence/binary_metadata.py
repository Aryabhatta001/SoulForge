"""Authorized binary metadata inspector (roadmap 0.6). Never executes or disassembles target bytes."""
import json
from hashlib import sha256

LIMIT = 16 * 1024 * 1024
SCHEMA_VERSION = "1"


def inspect_binary_metadata(data: bytes, *, fixture_id: str, authorized: bool, license_ref: str) -> dict:
    """Inspect minimal header metadata of an explicitly authorized project-owned binary fixture."""
    if not authorized:
        raise ValueError("binary inspection requires explicit authorization")
    if not isinstance(license_ref, str) or not license_ref.strip():
        raise ValueError("license_ref is required for authorized binary inspection")
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("binary data must be bytes")
    raw = bytes(data)
    if len(raw) > LIMIT:
        raise ValueError(f"binary exceeds {LIMIT} bytes")

    if raw.startswith(b"MZ"):
        fmt = "pe_coff"
    elif raw.startswith(b"\x7fELF"):
        fmt = "elf"
    elif raw[:4] in (b"\xfe\xed\xfa\xce", b"\xfe\xed\xfa\xcf", b"\xce\xfa\xed\xfe", b"\xcf\xfa\xed\xfe"):
        fmt = "mach_o"
    else:
        fmt = "unknown"

    unknowns = [
        {"aspect": "behavior", "reason": "binary internals and control flow are not inferred without disassembly/observations"},
    ]
    if fmt == "unknown":
        unknowns.append({"aspect": "format", "reason": "unrecognized binary header signature"})

    return {
        "version": SCHEMA_VERSION,
        "fixture_id": fixture_id,
        "authorized": True,
        "license_ref": license_ref.strip(),
        "bytes": len(raw),
        "sha256": sha256(raw).hexdigest(),
        "format": fmt,
        "imports": [],
        "unknowns": unknowns,
    }


def dumps_binary_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
