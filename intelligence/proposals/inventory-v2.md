# Proposal: Inventory v2

Status: **Draft proposal** for review by Akshay and Rehan. No analyzer code or
schema changes are included in this proposal.

Example output: [inventory-v2.example.json](inventory-v2.example.json).

## Purpose

Inventory v1 (`analysis.json`) emits a flat list of `ast.walk` symbols with no
parent relationship, qualified name, entry points, CLI flags, import
classification, side effects, or unknowns.

Inventory v2 proposes a richer **static-only** report built from Python's `ast`
module without importing or executing the target file. Every recorded item
carries a 1-indexed `line` number so consumers (Rust core and Studio) can cite
it as source evidence.

## Top-level fields

| Field | Type | Description |
| --- | --- | --- |
| `version` | string | Schema version, fixed to `"2"`. |
| `job_id` | string | SoulForge job identifier matching the job manifest. |
| `sha256` | string | Lowercase hex SHA-256 of the raw `source.py` bytes. |
| `analyzer_python_version` | string | `major.minor.micro` of the Python runtime that produced the report. |
| `symbols` | array | Declared classes, functions, async functions, and imports with hierarchy. |
| `entry_points` | array | Detected `__name__ == "__main__"` guards and `argparse` entry points. |
| `cli_arguments` | array | Options passed to `add_argument(...)`, with constant-only metadata. |
| `imports` | array | Static `import` / `from ... import ...` statements with classification. |
| `dynamic_imports` | array | Calls to `__import__` or `importlib` import helpers. |
| `side_effects` | array | Direct uses of recognized file, process, network, environment, or `eval`/`exec` APIs. |
| `unknowns` | array | Constructs the analyzer cannot resolve statically, with `line` and `reason`. |

## Item definitions

### `symbols`
- `id`: deterministic 0-based integer assigned in source-line order (tie-broken
  by column offset, then kind and name).
- `kind`: one of `FunctionDef`, `AsyncFunctionDef`, `ClassDef`, `Import`,
  `ImportFrom`.
- `name`: identifier name for classes/functions, or `ast.unparse(node)` for
  imports.
- `qualified_name`: dot-joined enclosing scope path (e.g. `ReportWriter.write`).
  For imports at top level, equals `name`.
- `parent_id`: `id` of the enclosing class or function, or `null` at module
  top level.
- `line`: 1-indexed source line number.

### `entry_points`
- `kind`: `main_guard`, `argparse_parser`, or `argparse_parse_args`.
- `api`: matched expression or guard text (e.g. `argparse.ArgumentParser`,
  `parse_args`, `__name__ == "__main__"`).
- `line`: 1-indexed source line number.

### `cli_arguments`
Extracted from `add_argument(...)` calls only when values are static constants:
- `flags`: list of string-literal option/positional names (e.g.
  `["--input", "-i"]`).
- `type`: type name (`"str"`, `"int"`, `"float"`, `"bool"`) only when given as a
  literal name/identifier; otherwise `null`.
- `default`: JSON literal (`string`, `number`, `boolean`, or `null`) only when
  given as an `ast.Constant`; otherwise `null` (and recorded in `unknowns`).
- `required`: boolean literal only when explicitly passed as `True`/`False`;
  otherwise `null`.
- `help`: string literal only when given as a constant string; otherwise `null`.
- `line`: 1-indexed source line number.

### `imports`
- `module`: imported module name (leading dots such as `"."` for relative
  imports).
- `names`: list of imported names (the module itself for plain `import x`, or
  the imported attributes for `from x import a, b`).
- `classification`: one of:
  - `stdlib` — top-level module name is in `sys.stdlib_module_names`.
  - `relative` — `from . import ...` or `level > 0`.
  - `third_party` — syntactically valid non-relative import not in
    `sys.stdlib_module_names` (note: this does not distinguish local sibling
    modules without a project root, so see Limitations below).
  - `unresolved` — module name cannot be determined statically (e.g. dynamic
    expression or empty module with unresolved target).
- `line`: 1-indexed source line number.

### `dynamic_imports`
- `api`: matched API name (`"__import__"`, `"importlib.import_module"`, etc.).
- `target`: string literal module name when constant; otherwise `null` (and
  recorded in `unknowns`).
- `line`: 1-indexed source line number.

### `side_effects`
- `category`: one of `file`, `process`, `network`, `environment`, `eval_exec`.
- `api`: normalized API name (e.g. `Path.read_text`, `os.environ.get`,
  `subprocess.run`, `urllib.request.urlopen`, `eval`, `exec`).
- `line`: 1-indexed source line number.

### `unknowns`
- `line`: 1-indexed source line number.
- `reason`: concise, deterministic explanation of what could not be resolved
  statically.

## Sample source (with line numbers)

SHA-256 (UTF-8, LF line endings, 852 bytes):
`356ec3847cc2c7c07b95c52f5da0a9076ef2b0ab379831398b59dce1ed91f16c`

```python
 1: import argparse
 2: import importlib
 3: import os
 4: from pathlib import Path
 5: import requests
 6: from . import helpers
 7: 
 8: 
 9: class ReportWriter:
10:     def write(self, path, text):
11:         Path(path).write_text(text, encoding="utf-8")
12: 
13: 
14: def build_parser():
15:     parser = argparse.ArgumentParser(description="Format a local report")
16:     parser.add_argument("--input", "-i", type=str, required=True, help="Input file path")
17:     parser.add_argument("--limit", type=int, default=10, help="Maximum lines to read")
18:     parser.add_argument("--plugin", default=os.environ.get("REPORT_PLUGIN"))
19:     return parser
20: 
21: 
22: def main():
23:     args = build_parser().parse_args()
24:     if args.plugin:
25:         importlib.import_module(args.plugin)
26:     data = Path(args.input).read_text(encoding="utf-8")
27:     ReportWriter().write("out.txt", data[:args.limit])
28: 
29: 
30: if __name__ == "__main__":
31:     main()
```

Note on the sample:
- `requests` (line 5) is not in Python 3.12.10 `sys.stdlib_module_names`, so it
  is classified as `third_party`.
- `os.environ.get("REPORT_PLUGIN")` (line 18) is recorded as an `environment`
  side effect and as an `unknown` because it is a non-constant CLI `default`;
  `cli_arguments[2].default` is `null`, not guessed.
- `ReportWriter().write(...)` (line 27) is a call to a user-defined method, not
  a direct stdlib file API, so it is **not** guessed as a `side_effects` entry
  (the underlying `Path.write_text` call inside `ReportWriter.write` is recorded
  at line 11).

## Rules

1. **Static only:** never import, compile-and-exec, or run the target source.
2. **Deterministic ordering:** every array is sorted by ascending `line`
   (tie-broken deterministically by column offset, then textual key). Output JSON
   uses stable key ordering and no timestamps or random IDs.
3. **Evidence required:** every item in `symbols`, `entry_points`,
   `cli_arguments`, `imports`, `dynamic_imports`, `side_effects`, and `unknowns`
   carries a 1-indexed `line`.
4. **No guesses:** non-constant values are emitted as `null` and explained in
   `unknowns`. None of the fields in this schema are inferred or guessed from
   runtime behavior or comments.
5. **No secrets, no network:** no environment values, credentials, or external
   package metadata are read or contacted.
6. **Stdlib check:** `stdlib` classification uses the analyzer runtime's
   `sys.stdlib_module_names` (recorded via `analyzer_python_version`).

## Limitations and unsupported constructs

- **Single file only:** cross-file call graphs, local sibling-module resolution,
  and re-exports are unsupported.
- **No type inference or aliasing:** aliased imports (e.g.
  `from pathlib import Path as P`), reassigned API objects, decorators,
  `getattr(...)` dispatch, and wrapper methods (like `ReportWriter.write`) are
  not traced to underlying side effects.
- **No control-flow or runtime evaluation:** computed `argparse` flags,
  subparsers built dynamically in loops, `f`-string or variable `help`/`default`
  values, and dynamic `importlib.import_module` targets are emitted as `null`
  and logged in `unknowns`.
- **Non-`argparse` CLIs:** `click`, `typer`, `docopt`, and raw `sys.argv`
  parsing are unsupported in v2.
- **Syntax / encoding boundaries:** same as v1 (UTF-8, single file, bounded
  input size).
- **Compatibility:** v2 is a proposed separate schema (`"version": "2"`). It
  does not replace or alter v1 `analysis.json` until agreed with Akshay and
  Rehan.
