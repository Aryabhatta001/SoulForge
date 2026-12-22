"""Static JavaScript / Node.js analyzer (roadmap 0.3). Never executes JS or Node."""
import json
import re
from hashlib import sha256
from pathlib import Path

LIMIT = 1024 * 1024
SCHEMA_VERSION = "1"

NODE_BUILTINS = frozenset({
    "assert", "buffer", "child_process", "cluster", "console", "crypto", "dgram",
    "dns", "events", "fs", "http", "http2", "https", "module", "net", "os",
    "path", "perf_hooks", "process", "querystring", "readline", "stream",
    "string_decoder", "timers", "tls", "tty", "url", "util", "v8", "vm",
    "worker_threads", "zlib",
})

_ESM_IMPORT_RE = re.compile(r"""^\s*import\s+(?:.+?\s+from\s+)?['"]([^'"]+)['"]""")
_REQUIRE_RE = re.compile(r"""\brequire\(\s*['"]([^'"]+)['"]\s*\)""")
_DYNAMIC_REQUIRE_RE = re.compile(r"""\brequire\(\s*(?!['"])([^)]+)\)""")
_DYNAMIC_IMPORT_RE = re.compile(r"""\bimport\(\s*([^)]+)\)""")
_CONST_STR_RE = re.compile(r"""^\s*['"]([^'"]+)['"]\s*$""")

_PROMISE_PATTERNS = (
    ("async_function", re.compile(r"\basync\s+(?:function\b|\([^)]*\)\s*=>|[A-Za-z_$][\w$]*\s*=>)")),
    ("await", re.compile(r"\bawait\b")),
    ("new_promise", re.compile(r"\bnew\s+Promise\b")),
    ("promise_combinator", re.compile(r"\bPromise\.(?:all|allSettled|any|race|resolve|reject)\b")),
    ("promise_chain", re.compile(r"\.(?:then|catch|finally)\s*\(")),
)

_EVENT_PATTERNS = (
    ("emitter_class", re.compile(r"\bEventEmitter\b")),
    ("listener", re.compile(r"\.(?:on|once|addEventListener|removeListener)\s*\(")),
    ("emit", re.compile(r"\.emit\s*\(")),
)

_ERROR_PATTERNS = (
    ("try_block", re.compile(r"\btry\s*\{")),
    ("catch_block", re.compile(r"\bcatch\s*(?:\([^)]*\))?\s*\{")),
    ("throw_statement", re.compile(r"\bthrow\b")),
    ("process_error_hook", re.compile(r"""\bprocess\.on\(\s*['"](?:uncaughtException|unhandledRejection)['"]""")),
)

_SIDE_EFFECT_PATTERNS = (
    ("file", "fs", re.compile(r"\bfs\.(?:readFile|readFileSync|writeFile|writeFileSync|unlink|rm|mkdir|open|createReadStream|createWriteStream)\b")),
    ("process", "child_process", re.compile(r"\b(?:child_process\.)?(?:exec|execSync|execFile|spawn|spawnSync|fork)\s*\(")),
    ("network", "network", re.compile(r"\b(?:fetch|http\.request|https\.request|http\.get|https\.get|net\.connect)\s*\(")),
    ("environment", "process.env", re.compile(r"\bprocess\.env\b")),
    ("eval_exec", "eval", re.compile(r"\b(?:eval|new\s+Function)\s*\(")),
)


def _strip_comments_preserve_lines(text: str) -> str:
    """Replace // and /* ... */ comments with spaces while keeping newlines intact."""
    result = []
    i = 0
    n = len(text)
    in_str = None
    while i < n:
        ch = text[i]
        nxt = text[i + 1] if i + 1 < n else ""
        if in_str:
            result.append(ch)
            if ch == "\\" and i + 1 < n:
                result.append(nxt)
                i += 2
                continue
            if ch == in_str:
                in_str = None
            i += 1
            continue
        if ch in ('"', "'", "`"):
            in_str = ch
            result.append(ch)
            i += 1
            continue
        if ch == "/" and nxt == "/":
            while i < n and text[i] != "\n":
                result.append(" ")
                i += 1
            continue
        if ch == "/" and nxt == "*":
            result.append("  ")
            i += 2
            while i < n and not (text[i] == "*" and (text[i + 1] if i + 1 < n else "") == "/"):
                result.append("\n" if text[i] == "\n" else " ")
                i += 1
            if i < n:
                result.append("  ")
                i += 2
            continue
        result.append(ch)
        i += 1
    return "".join(result)


def _classify_js_module(specifier: str) -> str:
    if specifier.endswith(".node"):
        return "native_addon"
    if specifier.startswith("./") or specifier.startswith("../") or specifier.startswith("/"):
        return "relative"
    normalized = specifier[len("node:"):] if specifier.startswith("node:") else specifier
    top = normalized.split("/")[0]
    if top in NODE_BUILTINS:
        return "node_builtin"
    return "npm_package"


def analyze_node_source(data: bytes, *, module_id: str) -> dict:
    """Analyze a single JavaScript/Node source file statically and deterministically."""
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("source data must be bytes")
    data = bytes(data)
    if len(data) > LIMIT:
        raise ValueError(f"file exceeds {LIMIT} bytes")

    raw_text = data.decode("utf-8-sig")
    cleaned = _strip_comments_preserve_lines(raw_text)

    imports = []
    dynamic_imports = []
    promises = []
    events = []
    errors = []
    side_effects = []
    unsupported_dependencies = []
    unknowns = []

    for lineno, line in enumerate(cleaned.splitlines(), start=1):
        for pattern, kind in ((_ESM_IMPORT_RE, "esm"), (_REQUIRE_RE, "cjs")):
            for m in pattern.finditer(line):
                spec = m.group(1)
                classification = _classify_js_module(spec)
                entry = {
                    "kind": kind,
                    "module": spec,
                    "classification": classification,
                    "line": lineno,
                }
                imports.append(entry)
                if classification in ("npm_package", "native_addon"):
                    unsupported_dependencies.append(entry)
                    unknowns.append({
                        "line": lineno,
                        "reason": f"unsupported {classification} dependency ({spec})",
                    })

        for m in _DYNAMIC_REQUIRE_RE.finditer(line):
            expr = m.group(1).strip()
            dynamic_imports.append({"api": "require", "target": None, "line": lineno})
            unknowns.append({"line": lineno, "reason": f"dynamic require argument ({expr})"})

        for m in _DYNAMIC_IMPORT_RE.finditer(line):
            expr = m.group(1).strip()
            const = _CONST_STR_RE.match(expr)
            if const:
                spec = const.group(1)
                classification = _classify_js_module(spec)
                dynamic_imports.append({"api": "import()", "target": spec, "line": lineno})
                if classification in ("npm_package", "native_addon"):
                    unsupported_dependencies.append({
                        "kind": "dynamic_import",
                        "module": spec,
                        "classification": classification,
                        "line": lineno,
                    })
                    unknowns.append({
                        "line": lineno,
                        "reason": f"unsupported {classification} dynamic import ({spec})",
                    })
            else:
                dynamic_imports.append({"api": "import()", "target": None, "line": lineno})
                unknowns.append({"line": lineno, "reason": f"dynamic import() argument ({expr})"})

        for kind, pat in _PROMISE_PATTERNS:
            if pat.search(line):
                promises.append({"kind": kind, "line": lineno})

        for kind, pat in _EVENT_PATTERNS:
            if pat.search(line):
                events.append({"kind": kind, "line": lineno})

        for kind, pat in _ERROR_PATTERNS:
            if pat.search(line):
                errors.append({"kind": kind, "line": lineno})

        for category, api, pat in _SIDE_EFFECT_PATTERNS:
            if pat.search(line):
                side_effects.append({"category": category, "api": api, "line": lineno})
                if category == "eval_exec":
                    unknowns.append({"line": lineno, "reason": f"dynamic code execution ({api})"})

    return {
        "version": SCHEMA_VERSION,
        "module_id": module_id,
        "language": "javascript",
        "sha256": sha256(data).hexdigest(),
        "imports": imports,
        "dynamic_imports": dynamic_imports,
        "promises": promises,
        "events": events,
        "errors": errors,
        "side_effects": side_effects,
        "unsupported_dependencies": unsupported_dependencies,
        "unknowns": unknowns,
    }


def analyze_node_file(path: Path) -> dict:
    """Read a regular local JS file safely and return its static analysis."""
    path = Path(path)
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"expected regular file at {path}")
    with path.open("rb") as stream:
        data = stream.read(LIMIT + 1)
    if len(data) > LIMIT:
        raise ValueError(f"file exceeds {LIMIT} bytes")
    return analyze_node_source(data, module_id=path.name)


def dumps_node_report(report: dict) -> str:
    """Serialize a Node analysis report deterministically with LF line endings."""
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
