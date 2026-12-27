# Rudraraj v0.1 acceptance packet (pending checklist)

- **Date:** 2026-12-27
- **Commit:** `f40d5ac` (`main`)
- **Python runtime:** `Python 3.13.17`
- **Status:** Evidence prepared for the joint v0.1 review. **HOLD** until Docker-backed `swap_args.py` `verify`/`export` is re-run with Docker Desktop running, Rudraraj personally confirms license/authorship, and Akshay/Rehan record joint acceptance.

## 1. Inventory-v2 producer contract (`docs/inventory-v2-inspection.md`)

- Verified live on `f40d5ac` by running `py -3.13 -I intelligence/worker.py inventory <id>` followed by `soulforge inspect-inventory-v2 <id>` on both `swap_args.py` (`swap-v01`) and `keyword_arg.py` (`kw-v01`):
  - `worker inventory`: exit `0`, stderr `''` on both fixtures.
  - `soulforge inspect-inventory-v2`: exit `0` on both fixtures.
  - Returned wrapper: `kind: "inventory_v2_inspection"`, `authority: "none"`, nested `inventory.version: "2"`, `symbols: [{"id": 0, "kind": "FunctionDef", "name": "swap", "qualified_name": "swap", "parent_id": null, "line": 1}]`.
- Recommended canonical wrapper shape (from `09-rudraraj-fixture-provenance-and-v2-response.md`): keep v1 `analysis.json` and v2 `inventory.json` strictly separate; standardize consumer inspection wrappers on `kind` + `job_id` + `revision` + `source.sha256` + `inventory_sha256`.

## 2. Native Rust lifecycle integration & fail-closed unsupported handling

- Live run on `f40d5ac` with rebuilt `target/debug/soulforge.exe` (`cargo build --locked`, `19.37s`):
  - `swap-v01` (`verification/fixtures/swap_args.py`): `init` → `import` → `analyze` → `inventory` → `inspect-inventory-v2` → `draft` all exited `0`, reaching `state: "drafted"`.
  - `kw-v01` (`verification/fixtures/keyword_arg.py`): `import` → `analyze` → `inventory` → `inspect-inventory-v2` exited `0`; `draft` exited `1` with:
    ```text
    [worker_exit_failure] worker exited with code 1 (stdout: 0 bytes; stderr: 25 bytes)
    ```
  - Resulting state on `kw-v01`: `state: "analyzed"`, `active_action: null`, `draft/` directory exists: `False` (fail-closed, no raw worker stream leaked).
- Offline workflow bridge (`intelligence/workflow.py`) connects `inventory.py`, `translate.py`, `repair.py`, and optional `providers.Provider` without mutating input bytes (`verification/test_workflow.py` passes).

## 3. Live `verify`/`export` check on `swap_args.py` (Docker status)

- On this exact run (2026-12-27), `verify` and `export` exited `1` (`stderr: 254 bytes`) and left `swap-v01` safely in `state: "drafted"` (`revision: 9`, `stdout_sha256: null`).
- Cause verified directly with `docker info --format "{{.ServerVersion}}"`: Docker Desktop daemon is **not currently running** (`open //./pipe/dockerDesktopLinuxEngine: The system cannot find the file specified.`).
- **Action needed when Docker Desktop is started:** re-run `verify swap-v01 --approve` and `export swap-v01 --approve` on `swap_args.py` to capture the live dual-runtime `verified.zip` checksums. (Previously, live Docker `test_pipeline.py` 13/13 and `test_cli.py` 10/10 passed on 2026-12-26 in `12-rudraraj-live-docker-verified.md`.)

## 4. Authorship & Apache 2.0 confirmation draft (for `@Rudrarajsinh-Rana` sign-off)

Verified SHA-256 digests (unchanged from `verification/fixtures/README.md` and `09-rudraraj-fixture-provenance-and-v2-response.md`):

- `verification/fixtures/swap_args.py` — `113` bytes — `ed1669d6d7bf788ccc610547a6a9d51643a7c214935e84a9494cb21d83d4b76c`
- `verification/fixtures/keyword_arg.py` — `126` bytes — `c98373559223cd4a3ab045600a3cad674511157093bdc5eae23189f5c62587ca`
- `intelligence/proposals/inventory-v2.example.json` — `4252` bytes — `1876f4a20391cbfef7be2deb5aa480e9555b6ef467e05bc66df6dcbde25a7745`

Draft statement pending explicit personal confirmation by `@Rudrarajsinh-Rana`: *"Written solely for SoulForge without external source code; contributed under Apache License 2.0 matching the repository `LICENSE`."*

## 5. Review of bounded repair / stopping policy (`docs/native-bounded-repair.md`)

Reviewed against `intelligence/repair.py` and `verification/evidence/07-rudraraj-repair-evidence.md`:

- **Aligned:** both enforce a strict attempt ceiling (2 attempts for `native-repair-plan`, configurable `max_attempts` in `RepairBudget`), reject unsupported/non-retryable constructs without retrying, require coded diagnostics (`E0308` with primary span in Rust; typed `DiagnosticCode` + SHA-256 fingerprint in Python), never mutate host source files, and leave the committed journal untouched on failure.
- **Note for joint review:** `docs/native-bounded-repair.md` covers the fixed injected-failure greeting scenario (`E0308`, exit `101` → exit `0`). General provider/worker bounded repair across arbitrary programs remains outside this v0.1 fixture proof.
