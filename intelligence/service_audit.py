"""Static background service polling and worker audit (roadmap 0.5.1)."""
import ast
import json
import warnings


def audit_python_service(data: bytes, *, module_id: str) -> dict:
    """Detect polling loops and thread/process worker spawns statically."""
    text = bytes(data).decode("utf-8-sig")
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", SyntaxWarning)
        tree = ast.parse(text)

    findings = []
    for node in ast.walk(tree):
        if isinstance(node, ast.While) and isinstance(node.test, ast.Constant) and node.test.value is True:
            for child in ast.walk(node):
                if isinstance(child, ast.Call):
                    name = ast.unparse(child.func)
                    if name in ("sleep", "time.sleep"):
                        findings.append({
                            "kind": "polling_loop",
                            "line": node.lineno,
                            "detail": f"while True loop with {name}({ast.unparse(child.args[0]) if child.args else ''})",
                            "alternative": "consider OS/file/queue event-driven wait with clean shutdown",
                        })
                        break
        elif isinstance(node, ast.Call):
            name = ast.unparse(node.func)
            if name in ("threading.Thread", "Thread", "multiprocessing.Process", "Process"):
                findings.append({
                    "kind": "worker_spawn",
                    "line": node.lineno,
                    "detail": f"spawns {name}",
                    "alternative": "verify shutdown lifecycle and whether a single event loop suffices",
                })

    findings.sort(key=lambda f: (f["line"], f["kind"], f["detail"]))
    return {
        "version": "1",
        "module_id": module_id,
        "findings": findings,
        "measured_savings": None,
        "note": "static suggestions only; responsiveness and resource savings require measurement",
    }


def dumps_service_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
