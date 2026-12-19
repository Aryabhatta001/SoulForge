"""Static inventory v2 analyzer. Never import or execute the target source."""
import ast
import json
import sys
import warnings
from hashlib import sha256

LIMIT = 1024 * 1024
SCHEMA_VERSION = "2"

ALLOWED_CLI_TYPES = {"str", "int", "float", "bool"}

SIDE_EFFECT_APIS = {
    # file
    "open": "file",
    "Path.open": "file",
    "Path.read_text": "file",
    "Path.read_bytes": "file",
    "Path.write_text": "file",
    "Path.write_bytes": "file",
    "os.remove": "file",
    "os.unlink": "file",
    "os.rename": "file",
    "shutil.rmtree": "file",
    # process
    "subprocess.run": "process",
    "subprocess.Popen": "process",
    "subprocess.call": "process",
    "subprocess.check_call": "process",
    "subprocess.check_output": "process",
    "os.system": "process",
    "os.popen": "process",
    # network
    "urllib.request.urlopen": "network",
    "socket.create_connection": "network",
    "socket.socket": "network",
    "http.client.HTTPConnection": "network",
    "http.client.HTTPSConnection": "network",
    # environment
    "os.environ.get": "environment",
    "os.getenv": "environment",
    "os.putenv": "environment",
    # eval / exec
    "eval": "eval_exec",
    "exec": "eval_exec",
    "compile": "eval_exec",
}

DYNAMIC_IMPORT_APIS = {
    "__import__",
    "importlib.import_module",
}


def _classify_module(module_name, level):
    if level > 0:
        return "relative"
    if not module_name:
        return "unresolved"
    top = module_name.split(".")[0]
    if top in sys.stdlib_module_names:
        return "stdlib"
    return "third_party"


def _dotted_name(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        prefix = _dotted_name(node.value)
        if prefix:
            return f"{prefix}.{node.attr}"
    return None


def _resolve_dotted(name, module_aliases, symbol_aliases):
    if not name:
        return None
    parts = name.split(".")
    head = parts[0]
    if head in symbol_aliases:
        mod, orig = symbol_aliases[head]
        base = f"{mod}.{orig}" if mod else orig
        if len(parts) == 1:
            return base
        return base + "." + ".".join(parts[1:])
    if head in module_aliases:
        base = module_aliases[head]
        if len(parts) == 1:
            return base
        return base + "." + ".".join(parts[1:])
    return name


def _normalize_call_api(func, module_aliases, symbol_aliases):
    if isinstance(func, ast.Attribute):
        if (
            isinstance(func.value, ast.Call)
            and _normalize_call_api(func.value.func, module_aliases, symbol_aliases)
            in ("pathlib.Path", "Path")
        ):
            return f"Path.{func.attr}"
        dotted = _dotted_name(func)
        resolved = _resolve_dotted(dotted, module_aliases, symbol_aliases)
        if resolved and resolved.startswith("pathlib.Path."):
            return "Path." + resolved[len("pathlib.Path."):]
        return resolved
    if isinstance(func, ast.Name):
        return _resolve_dotted(func.id, module_aliases, symbol_aliases)
    return None


def _collect_import_maps(tree):
    module_aliases = {}
    symbol_aliases = {}
    third_party_locals = set()

    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                local = alias.asname or alias.name.split(".")[0]
                if alias.asname:
                    module_aliases[local] = alias.name
                else:
                    module_aliases[local] = alias.name.split(".")[0]
                if _classify_module(alias.name, 0) == "third_party":
                    third_party_locals.add(local)
        elif isinstance(node, ast.ImportFrom):
            classification = _classify_module(node.module, node.level)
            mod = node.module or ""
            for alias in node.names:
                if alias.name == "*":
                    continue
                local = alias.asname or alias.name
                symbol_aliases[local] = (mod, alias.name)
                if classification == "third_party":
                    third_party_locals.add(local)

    return module_aliases, symbol_aliases, third_party_locals


def _collect_symbols(tree):
    raw_symbols = []
    symbol_kinds = (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.Import, ast.ImportFrom)

    def visit(node, scope):
        if isinstance(node, symbol_kinds):
            kind = type(node).__name__
            if isinstance(node, (ast.Import, ast.ImportFrom)):
                name = ast.unparse(node)
                qualified_name = name
            else:
                name = node.name
                qualified_name = ".".join([*(s["name"] for s in scope), name])
            record = {
                "kind": kind,
                "name": name,
                "qualified_name": qualified_name,
                "parent_node": scope[-1]["node"] if scope else None,
                "line": node.lineno,
                "col": getattr(node, "col_offset", 0),
                "node": node,
            }
            raw_symbols.append(record)
            if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef)):
                next_scope = [*scope, record]
                for child in ast.iter_child_nodes(node):
                    visit(child, next_scope)
            return
        for child in ast.iter_child_nodes(node):
            visit(child, scope)

    visit(tree, [])
    raw_symbols.sort(key=lambda r: (r["line"], r["col"], r["kind"], r["name"]))
    id_by_node = {r["node"]: idx for idx, r in enumerate(raw_symbols)}

    symbols = []
    for idx, r in enumerate(raw_symbols):
        parent_id = id_by_node[r["parent_node"]] if r["parent_node"] is not None else None
        symbols.append({
            "id": idx,
            "kind": r["kind"],
            "name": r["name"],
            "qualified_name": r["qualified_name"],
            "parent_id": parent_id,
            "line": r["line"],
        })
    return symbols


def _is_main_guard(node):
    if not isinstance(node, ast.If):
        return False
    test = node.test
    if (
        isinstance(test, ast.Compare)
        and len(test.ops) == 1
        and isinstance(test.ops[0], ast.Eq)
        and len(test.comparators) == 1
    ):
        left, right = test.left, test.comparators[0]
        if isinstance(left, ast.Name) and left.id == "__name__":
            return isinstance(right, ast.Constant) and right.value == "__main__"
        if isinstance(right, ast.Name) and right.id == "__name__":
            return isinstance(left, ast.Constant) and left.value == "__main__"
    return False


def _collect_imports(tree):
    entries = []
    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                entries.append((
                    (node.lineno, getattr(node, "col_offset", 0), alias.name),
                    {
                        "module": alias.name,
                        "names": [alias.name],
                        "classification": _classify_module(alias.name, 0),
                        "line": node.lineno,
                    },
                ))
        elif isinstance(node, ast.ImportFrom):
            module = ("." * node.level) + (node.module or "")
            names = [alias.name for alias in node.names]
            entries.append((
                (node.lineno, getattr(node, "col_offset", 0), module, tuple(names)),
                {
                    "module": module,
                    "names": names,
                    "classification": _classify_module(node.module, node.level),
                    "line": node.lineno,
                },
            ))
    entries.sort(key=lambda pair: pair[0])
    return [item for _, item in entries]


def _extract_cli_arg(call, module_aliases, symbol_aliases):
    flags = [
        arg.value
        for arg in call.args
        if isinstance(arg, ast.Constant) and isinstance(arg.value, str)
    ]
    kw = {k.arg: k.value for k in call.keywords if k.arg is not None}

    arg_type = None
    if "type" in kw:
        node = kw["type"]
        if isinstance(node, ast.Name) and node.id in ALLOWED_CLI_TYPES:
            arg_type = node.id

    default = None
    unknown = None
    if "default" in kw:
        node = kw["default"]
        if isinstance(node, ast.Constant) and isinstance(node.value, (str, int, float, bool, type(None))):
            default = node.value
        else:
            flag_label = flags[0] if flags else "<positional>"
            if isinstance(node, ast.Call):
                hint = _normalize_call_api(node.func, module_aliases, symbol_aliases) or ast.unparse(node.func)
            else:
                hint = ast.unparse(node)
            unknown = {
                "line": call.lineno,
                "reason": f"non-constant default argument for CLI option {flag_label} ({hint})",
            }

    required = None
    if "required" in kw:
        node = kw["required"]
        if isinstance(node, ast.Constant) and isinstance(node.value, bool):
            required = node.value

    help_text = None
    if "help" in kw:
        node = kw["help"]
        if isinstance(node, ast.Constant) and isinstance(node.value, str):
            help_text = node.value

    item = {
        "flags": flags,
        "type": arg_type,
        "default": default,
        "required": required,
        "help": help_text,
        "line": call.lineno,
    }
    return item, unknown


def _root_local_name(node):
    while isinstance(node, ast.Attribute):
        node = node.value
    if isinstance(node, ast.Name):
        return node.id
    return None


def build_inventory(data, job_id, *, python_version=None):
    """Build an inventory v2 dictionary from raw UTF-8 Python source bytes."""
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("source data must be bytes")
    data = bytes(data)
    if len(data) > LIMIT:
        raise ValueError(f"file exceeds {LIMIT} bytes")

    text = data.decode("utf-8-sig")
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", SyntaxWarning)
        tree = ast.parse(text)

    if python_version is None:
        vi = sys.version_info
        python_version = f"{vi.major}.{vi.minor}.{vi.micro}"

    module_aliases, symbol_aliases, third_party_locals = _collect_import_maps(tree)
    symbols = _collect_symbols(tree)
    imports = _collect_imports(tree)

    entry_points = []
    cli_arguments = []
    dynamic_imports = []
    side_effects = []
    unknowns = []

    for node in ast.walk(tree):
        col = getattr(node, "col_offset", 0)

        if _is_main_guard(node):
            entry_points.append((
                (node.lineno, col, "main_guard", '__name__ == "__main__"'),
                {
                    "kind": "main_guard",
                    "api": '__name__ == "__main__"',
                    "line": node.lineno,
                },
            ))
            continue

        if isinstance(node, ast.Call):
            api = _normalize_call_api(node.func, module_aliases, symbol_aliases)

            if api == "argparse.ArgumentParser":
                entry_points.append((
                    (node.lineno, col, "argparse_parser", api),
                    {"kind": "argparse_parser", "api": api, "line": node.lineno},
                ))

            if isinstance(node.func, ast.Attribute) and node.func.attr == "parse_args":
                entry_points.append((
                    (node.lineno, col, "argparse_parse_args", "parse_args"),
                    {"kind": "argparse_parse_args", "api": "parse_args", "line": node.lineno},
                ))

            if isinstance(node.func, ast.Attribute) and node.func.attr == "add_argument":
                item, unknown = _extract_cli_arg(node, module_aliases, symbol_aliases)
                cli_arguments.append((
                    (node.lineno, col, tuple(item["flags"])),
                    item,
                ))
                if unknown is not None:
                    unknowns.append((
                        (node.lineno, col, unknown["reason"]),
                        unknown,
                    ))

            if api in DYNAMIC_IMPORT_APIS:
                if node.args and isinstance(node.args[0], ast.Constant) and isinstance(node.args[0].value, str):
                    target = node.args[0].value
                else:
                    target = None
                    arg_hint = ast.unparse(node.args[0]) if node.args else "<missing>"
                    reason = f"non-constant module argument to {api} ({arg_hint})"
                    unknowns.append((
                        (node.lineno, col, reason),
                        {"line": node.lineno, "reason": reason},
                    ))
                dynamic_imports.append((
                    (node.lineno, col, api, target or ""),
                    {"api": api, "target": target, "line": node.lineno},
                ))

            if api in SIDE_EFFECT_APIS:
                category = SIDE_EFFECT_APIS[api]
                side_effects.append((
                    (node.lineno, col, category, api),
                    {"category": category, "api": api, "line": node.lineno},
                ))

            if api == "getattr":
                hint = ast.unparse(node)
                reason = f"dynamic attribute access via getattr ({hint})"
                unknowns.append((
                    (node.lineno, col, reason),
                    {"line": node.lineno, "reason": reason},
                ))
            else:
                root_local = _root_local_name(node.func)
                if root_local and root_local in third_party_locals:
                    resolved = api or ast.unparse(node.func)
                    reason = f"third-party call not analyzed ({resolved})"
                    unknowns.append((
                        (node.lineno, col, reason),
                        {"line": node.lineno, "reason": reason},
                    ))

    entry_points.sort(key=lambda pair: pair[0])
    cli_arguments.sort(key=lambda pair: pair[0])
    dynamic_imports.sort(key=lambda pair: pair[0])
    side_effects.sort(key=lambda pair: pair[0])
    unknowns.sort(key=lambda pair: pair[0])

    return {
        "version": SCHEMA_VERSION,
        "job_id": job_id,
        "sha256": sha256(data).hexdigest(),
        "analyzer_python_version": python_version,
        "symbols": symbols,
        "entry_points": [item for _, item in entry_points],
        "cli_arguments": [item for _, item in cli_arguments],
        "imports": imports,
        "dynamic_imports": [item for _, item in dynamic_imports],
        "side_effects": [item for _, item in side_effects],
        "unknowns": [item for _, item in unknowns],
    }


def dumps_inventory(report):
    """Serialize an inventory v2 report deterministically with LF line endings."""
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
