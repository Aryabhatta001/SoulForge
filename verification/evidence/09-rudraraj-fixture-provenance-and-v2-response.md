# Fixture provenance draft & Inventory v2 review response — Rudraraj (`@Rudrarajsinh-Rana`)

- **Date:** 2026-12-26
- **Commit:** `909c784ca7345e9a3f07ff9055842b44b9c4fae8` (`main`)
- **Status:** Draft evidence record prepared for `@Rudrarajsinh-Rana` sign-off and Akshay/Rehan review. **Not release approval.**

## 1. Assigned fixture hashes (re-verified on `909c784`)

| Path | Bytes | SHA-256 | Matches `verification/fixtures/README.md` | Expected behavior |
| --- | ---: | --- | --- | --- |
| `verification/fixtures/swap_args.py` | 113 | `ed1669d6d7bf788ccc610547a6a9d51643a7c214935e84a9494cb21d83d4b76c` | Yes | Supported: `stdout: "betaalpha\n"`, `stderr: ""`, `exit_code: 0`, `evidence: [{"line": 6, "stdout": "betaalpha\n"}]` |
| `verification/fixtures/keyword_arg.py` | 126 | `c98373559223cd4a3ab045600a3cad674511157093bdc5eae23189f5c62587ca` | Yes | Rejected: `line 6: wrong arguments`, no `draft/` directory created |
| `intelligence/proposals/inventory-v2.example.json` | 4252 | `1876f4a20391cbfef7be2deb5aa480e9555b6ef467e05bc66df6dcbde25a7745` | Yes | Matches `intelligence/inventory.py` output byte for byte (after swapping only `analyzer_python_version`) |

**Authorship / license confirmation (draft for `@Rudrarajsinh-Rana` to confirm):**
- All three files above were authored specifically for SoulForge during this repository's development with no external third-party source code copied.
- Proposed license: **Apache License 2.0** (matching the repository `LICENSE`). Formal contributor confirmation by `@Rudrarajsinh-Rana` remains required before release.

## 2. Response to `verification/evidence/08-inventory-v2-consumer-review.md`

### Canonical wrapper shape question
- Keep **v1 `analysis.json`** (`job` object + top-level `sha256`) and **v2 `inventory.json`** (`version: "2"`, `job_id`, top-level `sha256`) strictly separate — never silently adapt or fall back between v1 and v2.
- For **new consumer-facing inspection wrappers** (such as `inventory_v2_inspection`), recommend standardizing on:
  - explicit `kind` tag (e.g. `"inventory_v2_inspection"`),
  - `job_id` string (never a path),
  - committed `revision`,
  - nested `source.sha256` (matching `schemas/ir.json`) plus `inventory_sha256` of the raw `inventory.json` bytes.
- This lets Studio dispatch strictly on `kind` + `version` without breaking v1 `analysis.json` or existing v2 `inventory.json` byte-for-byte fixtures.

### Field decisions alignment
- All 11 top-level v2 fields in `intelligence/inventory.py` match the draft conditions in `docs/akshay-core-review-2026-12-22.md` and `verification/evidence/08-inventory-v2-consumer-review.md`:
  - `version` is fixed to `"2"`.
  - `cli_arguments` emit constant literals or `null` (never guessed as `false`).
  - `imports` classification is advisory and records `analyzer_python_version`.
  - `side_effects` are warning metadata only, never authorization.
  - `unknowns` explicitly surface non-constant defaults, dynamic imports, `getattr(...)`, and third-party calls.

## 3. Host Python 3.13 status (Priority 01)

Checked `py --list` on 2026-12-26:
- Installed: `3.14.5`, `3.12`, `3.11`, Astral CPython `3.14.6`/`3.14.5`/`3.14.0`.
- **Missing:** Python **3.13** is still not installed on this Windows host.
- Therefore, `py -3.13 -I verification/test_cli.py` and live Docker verification remain **blocked / not run** on this host. No silent fallback to Python 3.12 was made in `crates/cli/src/main.rs`.
