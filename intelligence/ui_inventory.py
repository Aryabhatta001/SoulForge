"""Static UI structure, action, and asset inventory (roadmap 0.4.1)."""
import json
import re
from hashlib import sha256

LIMIT = 1024 * 1024
SCHEMA_VERSION = "1"

_ELEMENT_RE = re.compile(r"<(button|form|input|a|img|section|main)\b([^>]*)>", re.IGNORECASE)
_COMPONENT_RE = re.compile(r"\b(?:function|const)\s+([A-Z][A-Za-z0-9_]*)\b")
_HANDLER_RE = re.compile(r"\b(onClick|onSubmit|onChange|href|src)\s*=\s*(?:\"([^\"]*)\"|'([^']*)'|\{([^}]+)\})")


def analyze_ui_source(data: bytes, *, screen_id: str) -> dict:
    """Extract screens, actions, assets, and unknowns statically from HTML/JSX/TSX."""
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("source data must be bytes")
    data = bytes(data)
    if len(data) > LIMIT:
        raise ValueError(f"file exceeds {LIMIT} bytes")

    text = data.decode("utf-8-sig")
    components = []
    actions = []
    assets = []
    unknowns = []

    for lineno, line in enumerate(text.splitlines(), start=1):
        for cm in _COMPONENT_RE.finditer(line):
            components.append({"name": cm.group(1), "line": lineno})
        for em in _ELEMENT_RE.finditer(line):
            tag = em.group(1).lower()
            attrs = em.group(2)
            for hm in _HANDLER_RE.finditer(attrs):
                attr = hm.group(1)
                static_val = hm.group(2) if hm.group(2) is not None else hm.group(3)
                expr_val = hm.group(4)
                if attr == "src":
                    assets.append({
                        "tag": tag,
                        "src": static_val if static_val is not None else None,
                        "approved": False,
                        "line": lineno,
                    })
                    unknowns.append({
                        "line": lineno,
                        "reason": f"asset usage on <{tag}> requires human approval",
                    })
                elif attr == "href" and static_val is not None:
                    actions.append({"tag": tag, "kind": "link", "target": static_val, "line": lineno})
                elif attr in ("onClick", "onSubmit", "onChange"):
                    actions.append({
                        "tag": tag,
                        "kind": attr,
                        "target": static_val if static_val is not None else None,
                        "line": lineno,
                    })
                    if expr_val is not None:
                        unknowns.append({
                            "line": lineno,
                            "reason": f"dynamic {attr} handler ({expr_val.strip()}) not statically verified",
                        })

    return {
        "version": SCHEMA_VERSION,
        "screen_id": screen_id,
        "sha256": sha256(data).hexdigest(),
        "components": components,
        "actions": actions,
        "assets": assets,
        "unknowns": unknowns,
    }


def dumps_ui_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
