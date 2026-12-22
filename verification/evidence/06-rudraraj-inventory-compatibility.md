# Inventory v2 compatibility check — Rudraraj (`@Rudrarajsinh-Rana`)

- Commit: `bcf844a`
- Fixture: `verification/greeting.py` (permitted project fixture)
- Job ID: `compat-greeting` (fresh temporary workspace)
- Python runtime: `py -3.12` (`Python 3.12.10`) — note `py -3.13` is not installed on this Windows host.

## Execution sequence and results

1. `worker.py import compat-greeting verification/greeting.py --workspace <tmp>` → exit `0`.
2. **Failure case (inventory before analyze):**
   `worker.py inventory compat-greeting --workspace <tmp>` → exit `1`, stderr: `'run analyze first'`, `artifacts/job-compat-greeting/` exists: `False`.
3. `worker.py analyze compat-greeting --workspace <tmp>` → exit `0`, stderr: `''`.
4. `worker.py inventory compat-greeting --workspace <tmp>` → exit `0`, stderr: `''`.
5. **Repeat immutability check:**
   `worker.py inventory compat-greeting --workspace <tmp>` → exit `1`, stderr: `[Errno 17] File exists: '.../inventory.json'`.
6. `analysis.json` remained present and untouched alongside `inventory.json`.

## Generated `inventory.json` (`job_id: "compat-greeting"`)

```json
{
  "version": "2",
  "job_id": "compat-greeting",
  "sha256": "03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5",
  "analyzer_python_version": "3.12.10",
  "symbols": [
    {
      "id": 0,
      "kind": "FunctionDef",
      "name": "greet",
      "qualified_name": "greet",
      "parent_id": null,
      "line": 1
    }
  ],
  "entry_points": [
    {
      "kind": "main_guard",
      "api": "__name__ == \"__main__\"",
      "line": 5
    }
  ],
  "cli_arguments": [],
  "imports": [],
  "dynamic_imports": [],
  "side_effects": [],
  "unknowns": []
}
```

## Comparison with `intelligence/proposals/inventory-v2.example.json`

- Top-level keys match in exact order: `version`, `job_id`, `sha256`, `analyzer_python_version`, `symbols`, `entry_points`, `cli_arguments`, `imports`, `dynamic_imports`, `side_effects`, `unknowns`.
- All item keys match in exact order (`symbols`: `id`, `kind`, `name`, `qualified_name`, `parent_id`, `line`; `entry_points`: `kind`, `api`, `line`).
- Source line numbers are 1-based and match `verification/greeting.py` (`def greet` on line 1; `if __name__ == "__main__":` on line 5).
- `cli_arguments`, `imports`, `dynamic_imports`, `side_effects`, and `unknowns` are empty arrays (none present in `greeting.py`), matching the schema shape.
- `py -3.12 -I verification/test_inventory.py` also confirmed byte-for-byte parity between `intelligence/inventory.py` and `intelligence/proposals/inventory-v2.example.json` (swapping only `analyzer_python_version`).

## Handover for Rehan (Studio)

For `job_id: "compat-greeting"` (`verification/greeting.py`):
- **Expected symbols:** `greet` (`FunctionDef`, `qualified_name: "greet"`, `parent_id: null`, `line: 1`).
- **Expected entry points:** `main_guard` (`api: "__name__ == \"__main__\""`, `line: 5`).
- **Expected unknowns:** `[]` (none).
- **v1 compatibility:** `analysis.json` remains intact and unchanged for existing v1 consumers.

## Fields Rust and Studio still need to review

Aligned with Akshay's draft decisions in `docs/akshay-core-review-2026-12-22.md`:

- **Rust (core):** confirm strict distinct v2 reader semantics (never falling back to v1) for `version`, `job_id`, `sha256`, `analyzer_python_version`, `symbols` (parent ID integrity and positive in-range lines), `entry_points`, `cli_arguments` (constant-only vs `null`/unknown), `imports` (advisory classification), `dynamic_imports`, `side_effects` (warning only, not authorization), and `unknowns`.
- **Studio:** confirm UI rendering for hierarchical `symbols` (`qualified_name`, `parent_id`), `entry_points`, `cli_arguments` (distinguishing `null`/unknown from `false`/absent), `imports.classification`, `side_effects` warnings, and `unknowns` list without hiding blockers.
