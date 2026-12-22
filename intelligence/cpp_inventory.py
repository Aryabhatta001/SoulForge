"""Static C/C++ module boundary and semantic-risk scanner (roadmap 0.8)."""
import json
import re
from hashlib import sha256

LIMIT = 1024 * 1024
SCHEMA_VERSION = "1"

_INCLUDE_RE = re.compile(r'^\s*#\s*include\s*([<"])([^>"]+)[>"]')
_EXTERN_C_RE = re.compile(r'\bextern\s+"C"')
_TYPE_RE = re.compile(r"\b(struct|class|enum)\s+([A-Za-z_]\w*)\s*(?:\{|:)")
_FUNC_RE = re.compile(
    r"^\s*(?:(?:static|inline|extern|virtual|constexpr|const)\s+)*"
    r"([A-Za-z_][\w:*&<> ]*?)\s+([A-Za-z_]\w*)\s*\(([^)]*)\)\s*(?:const\s*)?(?:\{|;)"
)
_RISK_PATTERNS = (
    ("manual_memory", "malloc/free/new/delete", re.compile(r"\b(?:malloc|calloc|realloc|free|new|delete)\b")),
    ("unsafe_string_api", "strcpy/sprintf/gets", re.compile(r"\b(?:strcpy|strcat|sprintf|gets)\s*\(")),
    ("raw_cast", "reinterpret_cast", re.compile(r"\breinterpret_cast\s*<")),
    ("inline_asm", "asm", re.compile(r"\b(?:__asm__|asm)\s*\(")),
)


def analyze_cpp_source(data: bytes, *, module_id: str) -> dict:
    """Scan a single C/C++ source or header statically for ABI boundaries and risks."""
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("source data must be bytes")
    data = bytes(data)
    if len(data) > LIMIT:
        raise ValueError(f"file exceeds {LIMIT} bytes")

    text = data.decode("utf-8-sig")
    includes = []
    abi_boundaries = []
    symbols = []
    semantic_risks = []
    unknowns = []

    for lineno, line in enumerate(text.splitlines(), start=1):
        stripped = line.strip()
        if stripped.startswith("//"):
            continue
        m = _INCLUDE_RE.match(line)
        if m:
            is_system = m.group(1) == "<"
            includes.append({
                "header": m.group(2),
                "classification": "system" if is_system else "local",
                "line": lineno,
            })
            continue
        if _EXTERN_C_RE.search(line):
            abi_boundaries.append({"kind": "extern_c", "line": lineno})
        m = _TYPE_RE.search(line)
        if m:
            symbols.append({"kind": m.group(1), "name": m.group(2), "line": lineno})
        else:
            m = _FUNC_RE.match(line)
            if m and m.group(2) not in ("if", "for", "while", "switch", "return"):
                symbols.append({
                    "kind": "function",
                    "name": m.group(2),
                    "return_type": m.group(1).strip(),
                    "line": lineno,
                })
        for category, api, pat in _RISK_PATTERNS:
            if pat.search(line):
                semantic_risks.append({"category": category, "api": api, "line": lineno})
                unknowns.append({
                    "line": lineno,
                    "reason": f"unsafe/semantic risk ({api}) requires explicit justification",
                })

    return {
        "version": SCHEMA_VERSION,
        "module_id": module_id,
        "language": "c_cpp",
        "sha256": sha256(data).hexdigest(),
        "includes": includes,
        "abi_boundaries": abi_boundaries,
        "symbols": symbols,
        "semantic_risks": semantic_risks,
        "unknowns": unknowns,
    }


def dumps_cpp_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
