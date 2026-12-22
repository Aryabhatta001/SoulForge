"""Static Java and C# source analyzers (roadmap 0.7). Never compiles or executes target code."""
import json
import re
from hashlib import sha256

LIMIT = 1024 * 1024
SCHEMA_VERSION = "1"

# Java
_JAVA_PACKAGE_RE = re.compile(r"^\s*package\s+([A-Za-z_][\w.]*)\s*;")
_JAVA_IMPORT_RE = re.compile(r"^\s*import\s+(static\s+)?([A-Za-z_][\w.*]*)\s*;")
_JAVA_TYPE_RE = re.compile(r"\b(class|interface|record|enum)\s+([A-Za-z_][\w]*)")
_JAVA_METHOD_RE = re.compile(
    r"^\s*(?:(?:public|private|protected|static|final|abstract|synchronized|native)\s+)+"
    r"([A-Za-z_][\w<>\[\], ?]*)\s+([A-Za-z_][\w]*)\s*\(([^)]*)\)"
)
_JAVA_STDLIB_PREFIXES = ("java.", "javax.", "jdk.")
_JAVA_SIDE_EFFECTS = (
    ("file", "java.io/nio", re.compile(r"\b(?:Files\.|FileInputStream|FileOutputStream|FileWriter|FileReader)\b")),
    ("process", "ProcessBuilder/Runtime", re.compile(r"\b(?:ProcessBuilder|Runtime\.getRuntime\(\)\.exec)\b")),
    ("network", "java.net", re.compile(r"\b(?:HttpClient|HttpURLConnection|Socket|ServerSocket)\b")),
    ("environment", "System.getenv", re.compile(r"\bSystem\.getenv\b")),
)

# C#
_CS_NAMESPACE_RE = re.compile(r"^\s*namespace\s+([A-Za-z_][\w.]*)\s*[;{]")
_CS_USING_RE = re.compile(r"^\s*using\s+(static\s+)?([A-Za-z_][\w.]*)\s*;")
_CS_TYPE_RE = re.compile(r"\b(class|interface|struct|record|enum)\s+([A-Za-z_][\w]*)")
_CS_METHOD_RE = re.compile(
    r"^\s*(?:(?:public|private|protected|internal|static|virtual|override|abstract|async|sealed)\s+)+"
    r"([A-Za-z_][\w<>\[\], ?]*)\s+([A-Za-z_][\w]*)\s*\(([^)]*)\)"
)
_CS_PINVOKE_RE = re.compile(r'\[\s*DllImport\s*\(\s*"([^"]+)"')
_CS_STDLIB_PREFIXES = ("System", "Microsoft.Win32")
_CS_SIDE_EFFECTS = (
    ("file", "System.IO", re.compile(r"\b(?:File\.|FileStream|StreamReader|StreamWriter|Directory\.)\b")),
    ("process", "Process.Start", re.compile(r"\bProcess\.Start\b")),
    ("network", "HttpClient/Socket", re.compile(r"\b(?:HttpClient|WebClient|TcpClient|Socket)\b")),
    ("environment", "Environment.GetEnvironmentVariable", re.compile(r"\bEnvironment\.GetEnvironmentVariable\b")),
)


def _check_bytes(data: bytes) -> str:
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("source data must be bytes")
    data = bytes(data)
    if len(data) > LIMIT:
        raise ValueError(f"file exceeds {LIMIT} bytes")
    return data.decode("utf-8-sig")


def analyze_java_source(data: bytes, *, module_id: str) -> dict:
    """Analyze a single Java source file statically and deterministically."""
    text = _check_bytes(data)
    package = None
    imports = []
    symbols = []
    side_effects = []
    unsupported_libraries = []
    unknowns = []

    for lineno, line in enumerate(text.splitlines(), start=1):
        stripped = line.strip()
        if stripped.startswith("//"):
            continue
        m = _JAVA_PACKAGE_RE.match(line)
        if m and package is None:
            package = m.group(1)
            continue
        m = _JAVA_IMPORT_RE.match(line)
        if m:
            is_static = bool(m.group(1))
            target = m.group(2)
            classification = "stdlib" if target.startswith(_JAVA_STDLIB_PREFIXES) else "third_party"
            entry = {"module": target, "static": is_static, "classification": classification, "line": lineno}
            imports.append(entry)
            if classification == "third_party":
                unsupported_libraries.append(entry)
                unknowns.append({"line": lineno, "reason": f"unsupported third-party Java library ({target})"})
            continue
        m = _JAVA_TYPE_RE.search(line)
        if m:
            symbols.append({"kind": m.group(1), "name": m.group(2), "line": lineno})
        else:
            m = _JAVA_METHOD_RE.match(line)
            if m:
                symbols.append({
                    "kind": "method",
                    "name": m.group(2),
                    "return_type": m.group(1).strip(),
                    "line": lineno,
                })
        if re.search(r"\bnative\b", line):
            unknowns.append({"line": lineno, "reason": "native JNI method cannot be analyzed statically"})
        for category, api, pat in _JAVA_SIDE_EFFECTS:
            if pat.search(line):
                side_effects.append({"category": category, "api": api, "line": lineno})

    return {
        "version": SCHEMA_VERSION,
        "module_id": module_id,
        "language": "java",
        "sha256": sha256(bytes(data)).hexdigest(),
        "package": package,
        "imports": imports,
        "symbols": symbols,
        "side_effects": side_effects,
        "unsupported_libraries": unsupported_libraries,
        "unknowns": unknowns,
    }


def analyze_csharp_source(data: bytes, *, module_id: str) -> dict:
    """Analyze a single C# source file statically and deterministically."""
    text = _check_bytes(data)
    namespace = None
    imports = []
    symbols = []
    side_effects = []
    unsupported_libraries = []
    unknowns = []

    for lineno, line in enumerate(text.splitlines(), start=1):
        stripped = line.strip()
        if stripped.startswith("//"):
            continue
        m = _CS_NAMESPACE_RE.match(line)
        if m and namespace is None:
            namespace = m.group(1)
            continue
        m = _CS_USING_RE.match(line)
        if m:
            is_static = bool(m.group(1))
            target = m.group(2)
            is_stdlib = any(target == p or target.startswith(p + ".") for p in _CS_STDLIB_PREFIXES)
            classification = "stdlib" if is_stdlib else "third_party"
            entry = {"module": target, "static": is_static, "classification": classification, "line": lineno}
            imports.append(entry)
            if classification == "third_party":
                unsupported_libraries.append(entry)
                unknowns.append({"line": lineno, "reason": f"unsupported third-party .NET library ({target})"})
            continue
        m = _CS_PINVOKE_RE.search(line)
        if m:
            unknowns.append({"line": lineno, "reason": f"P/Invoke DllImport({m.group(1)!r}) requires native ABI review"})
        m = _CS_TYPE_RE.search(line)
        if m:
            symbols.append({"kind": m.group(1), "name": m.group(2), "line": lineno})
        else:
            m = _CS_METHOD_RE.match(line)
            if m:
                symbols.append({
                    "kind": "method",
                    "name": m.group(2),
                    "return_type": m.group(1).strip(),
                    "line": lineno,
                })
        for category, api, pat in _CS_SIDE_EFFECTS:
            if pat.search(line):
                side_effects.append({"category": category, "api": api, "line": lineno})

    return {
        "version": SCHEMA_VERSION,
        "module_id": module_id,
        "language": "csharp",
        "sha256": sha256(bytes(data)).hexdigest(),
        "namespace": namespace,
        "imports": imports,
        "symbols": symbols,
        "side_effects": side_effects,
        "unsupported_libraries": unsupported_libraries,
        "unknowns": unknowns,
    }


def dumps_adapter_report(report: dict) -> str:
    """Serialize a Java or C# static analysis report deterministically with LF endings."""
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
