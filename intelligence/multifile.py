"""Static multi-file Python project analyzer. Never imports or executes target code."""
import json
import os
import sys
from hashlib import sha256
from pathlib import Path

from inventory import LIMIT as MAX_FILE_BYTES, build_inventory

SCHEMA_VERSION = "1"
MAX_FILES = 128
MAX_TOTAL_BYTES = 8 * 1024 * 1024
_SKIP_DIRS = {"__pycache__", ".git", ".venv", "venv", "target", "node_modules"}


def _is_reparse(path: Path) -> bool:
    if path.is_symlink():
        return True
    is_junction = getattr(path, "is_junction", None)
    if is_junction is not None and is_junction():
        return True
    return False


def _module_name(rel_posix: str) -> tuple[str, bool]:
    if rel_posix.endswith("/__init__.py"):
        return rel_posix[: -len("/__init__.py")].replace("/", "."), True
    if rel_posix == "__init__.py":
        return "__init__", True
    return rel_posix[: -len(".py")].replace("/", "."), False


def _resolve_import(source_module: str, is_package: bool, imp: dict, local_modules: set[str]) -> tuple[str, str]:
    raw_mod = imp["module"]
    classification = imp["classification"]

    if classification == "relative":
        dots = len(raw_mod) - len(raw_mod.lstrip("."))
        remainder = raw_mod[dots:]
        package_parts = source_module.split(".") if is_package else source_module.split(".")[:-1]
        up = dots - 1
        if up > len(package_parts):
            return raw_mod, "unresolved"
        base_parts = package_parts[: len(package_parts) - up] if up else list(package_parts)
        if remainder:
            target = ".".join([*base_parts, remainder])
            if target in local_modules:
                return target, "local"
            # Check `from . import submodule` vs `from .mod import name`
            return target, "unresolved"
        # `from . import a, b`
        if imp["names"]:
            candidate = ".".join([*base_parts, imp["names"][0]])
            if candidate in local_modules:
                return candidate, "local"
        base_target = ".".join(base_parts)
        if base_target in local_modules:
            return base_target, "local"
        return raw_mod, "unresolved"

    if classification == "unresolved":
        return raw_mod, "unresolved"

    # Absolute import: local modules take precedence over stdlib/third_party check.
    if raw_mod in local_modules:
        return raw_mod, "local"
    top = raw_mod.split(".")[0]
    if top in local_modules:
        return raw_mod, "local"
    if classification == "stdlib":
        return raw_mod, "stdlib"
    return raw_mod, "third_party"


def _find_cycles(local_edges: list[tuple[str, str]]) -> list[list[str]]:
    graph: dict[str, list[str]] = {}
    for src, dst in local_edges:
        graph.setdefault(src, []).append(dst)
    for key in graph:
        graph[key] = sorted(set(graph[key]))

    cycles: set[tuple[str, ...]] = set()
    visiting: list[str] = []
    in_stack: dict[str, int] = {}
    visited: set[str] = set()

    def dfs(node: str) -> None:
        in_stack[node] = len(visiting)
        visiting.append(node)
        for nxt in graph.get(node, ()):
            if nxt in in_stack:
                loop = visiting[in_stack[nxt]:]
                min_idx = min(range(len(loop)), key=lambda i: loop[i])
                canonical = tuple(loop[min_idx:] + loop[:min_idx])
                cycles.add(canonical)
            elif nxt not in visited:
                dfs(nxt)
        visiting.pop()
        del in_stack[node]
        visited.add(node)

    for node in sorted(graph):
        if node not in visited:
            dfs(node)

    return [list(c) for c in sorted(cycles)]


def _discover_python_files(root: Path) -> list[tuple[str, Path]]:
    if _is_reparse(root) or not root.is_dir():
        raise ValueError(f"expected local directory at {root}")
    root_resolved = root.resolve()
    found: list[tuple[str, Path]] = []

    for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
        current = Path(dirpath)
        dirnames[:] = sorted(d for d in dirnames if d not in _SKIP_DIRS)
        for d in list(dirnames):
            sub = current / d
            if _is_reparse(sub):
                raise ValueError(f"refusing symlink or junction directory: {sub}")
        for name in sorted(filenames):
            if not name.endswith(".py"):
                continue
            path = current / name
            if _is_reparse(path) or not path.is_file():
                raise ValueError(f"expected regular file at {path}")
            rel = path.resolve().relative_to(root_resolved).as_posix()
            found.append((rel, path))
            if len(found) > MAX_FILES:
                raise ValueError(f"project exceeds {MAX_FILES} Python files")

    found.sort(key=lambda pair: pair[0])
    return found


def analyze_project(root: Path, *, project_id: str, python_version: str | None = None) -> dict:
    """Analyze a multi-file Python project directory statically and deterministically."""
    root = Path(root)
    files = _discover_python_files(root)

    if python_version is None:
        vi = sys.version_info
        python_version = f"{vi.major}.{vi.minor}.{vi.micro}"

    total_bytes = 0
    raw_modules = []
    local_modules: set[str] = set()
    packages: set[str] = set()

    for rel, path in files:
        with path.open("rb") as stream:
            data = stream.read(MAX_FILE_BYTES + 1)
        if len(data) > MAX_FILE_BYTES:
            raise ValueError(f"file exceeds {MAX_FILE_BYTES} bytes: {rel}")
        total_bytes += len(data)
        if total_bytes > MAX_TOTAL_BYTES:
            raise ValueError(f"project exceeds {MAX_TOTAL_BYTES} bytes")
        mod_name, is_pkg = _module_name(rel)
        local_modules.add(mod_name)
        if is_pkg:
            packages.add(mod_name)
        raw_modules.append((rel, mod_name, is_pkg, data))

    modules = []
    edges = []
    local_edges: list[tuple[str, str]] = []
    unsupported_deps = []
    dynamic_imports = []
    side_effects = []
    unknowns = []

    for rel, mod_name, is_pkg, data in raw_modules:
        inv = build_inventory(data, project_id, python_version=python_version)
        modules.append({
            "path": rel,
            "module": mod_name,
            "sha256": sha256(data).hexdigest(),
            "is_package": is_pkg,
            "inventory": inv,
        })

        for imp in inv["imports"]:
            target, classification = _resolve_import(mod_name, is_pkg, imp, local_modules)
            edge = {
                "source_module": mod_name,
                "target_module": target,
                "classification": classification,
                "line": imp["line"],
            }
            edges.append(edge)
            if classification == "local":
                local_edges.append((mod_name, target))
            elif classification in ("third_party", "unresolved"):
                unsupported_deps.append(edge)

        for item in inv["dynamic_imports"]:
            dynamic_imports.append({"source_module": mod_name, **item})
        for item in inv["side_effects"]:
            side_effects.append({"source_module": mod_name, **item})
        for item in inv["unknowns"]:
            unknowns.append({"source_module": mod_name, **item})

    edges.sort(key=lambda e: (e["source_module"], e["line"], e["target_module"], e["classification"]))
    unsupported_deps.sort(key=lambda e: (e["source_module"], e["line"], e["target_module"], e["classification"]))
    dynamic_imports.sort(key=lambda x: (x["source_module"], x["line"], x["api"]))
    side_effects.sort(key=lambda x: (x["source_module"], x["line"], x["category"], x["api"]))
    unknowns.sort(key=lambda x: (x["source_module"], x["line"], x["reason"]))
    cycles = _find_cycles(local_edges)

    return {
        "version": SCHEMA_VERSION,
        "project_id": project_id,
        "analyzer_python_version": python_version,
        "packages": sorted(packages),
        "modules": modules,
        "edges": edges,
        "cycles": cycles,
        "unsupported_dependencies": unsupported_deps,
        "dynamic_imports": dynamic_imports,
        "side_effects": side_effects,
        "unknowns": unknowns,
        "summary": {
            "file_count": len(modules),
            "package_count": len(packages),
            "edge_count": len(edges),
            "cycle_count": len(cycles),
            "unsupported_dependency_count": len(unsupported_deps),
            "unknown_count": len(unknowns),
        },
    }


def dumps_project(report: dict) -> str:
    """Serialize a multi-file project report deterministically with LF line endings."""
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
