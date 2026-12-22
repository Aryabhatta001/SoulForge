# Local test gap report — Rudraraj (`@Rudrarajsinh-Rana`)

- Commit: `bcf844a`
- Date: 2026-12-22
- OS: Windows

## Installed Python runtimes (`py --list`)

```text
 -V:3.14 *        Python 3.14.5
 -V:3.12          Python 3.12 (64-bit)
 -V:3.11          Python 3.11 (64-bit)
 -V:Astral/CPython3.14.6 CPython 3.14.6 (64-bit)
 -V:Astral/CPython3.14.5 CPython 3.14.5 (64-bit)
 -V:Astral/CPython3.14.0 CPython 3.14.0 (64-bit)
```

Python **3.13** is **not installed** on this machine. Because `crates/cli/src/main.rs` explicitly launches `py -3.13 -I -X utf8` on Windows (confirmed passing by `launcher_tests::worker_launcher_preserves_isolated_utf8_and_windows_313_selection`), every CLI action that invokes the Python worker fails with exit code `103`.

## Blocker for Akshay

- **`py -3.13 -I verification/test_cli.py`** → exit `1`:
  ```text
  No suitable Python runtime found
  Pass --list (-0) to see all detected environments on your machine
  or set environment variable PYLAUNCHER_ALLOW_INSTALL to use winget
  or open the Microsoft Store to the requested version.
  ```
- **`py -3.12 -I verification/test_cli.py`** (after `cargo build --workspace --locked`) → exit `1`, `Ran 10 tests in 22.299s — FAILED (failures=7, skipped=1)`:
  - All 7 failures returned:
    ```text
    [worker_exit_failure] worker exited with code 103 (stdout: 0 bytes; stderr: 224 bytes)
    ```
  - 2 native tests not spawning `py -3.13` passed.
  - 1 Docker opt-in test (`test_live_verify_export_and_persisted_evidence`) was skipped (`SOULFORGE_CONTAINER_TEST` unset).

## Shared and additional checks run on `bcf844a`

| Command | Exit | Result |
| --- | --- | --- |
| `cargo fmt --all --check` | `0` | Passed (no output) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | `0` | Passed (`11.22s`) |
| `cargo build --workspace --locked` | `0` | Passed (`48.88s`) |
| `cargo test --workspace --locked` | `0` | **79 passed**, 0 failed, 0 ignored |
| `node verification/studio.cjs` | `0` | Passed (job, inventory, invalid input, contract, verification, IR, project, events) |
| `py -3.12 -I verification/test_worker.py` | `0` | **7 passed** (`7.900s`) |
| `py -3.12 -I verification/test_pipeline.py` | `0` | **13 run, 12 passed, 1 skipped** (Docker opt-in) |
| `py -3.12 -I verification/test_inventory.py` | `0` | **6 passed** (`0.730s`) |
| `py -3.12 -I verification/test_providers.py` | `0` | **6 passed** (`0.001s`) |
| `py -3.13 -I verification/test_cli.py` | `1` | Blocked — Python 3.13 not installed |
| `py -3.12 -I verification/test_cli.py` | `1` | 7 failed (CLI exited `103` due to missing `py -3.13`), 2 passed, 1 Docker skip |

## Skips and open gaps

- **Live Docker checks** (`$env:SOULFORGE_CONTAINER_TEST = "1"` for `test_pipeline.py` and `test_cli.py`): **not run / skipped** (kept separate from the Python 3.13 blocker).
- **Resolution needed on this host:** install Python 3.13 (or run on a Windows machine with Python 3.13 registered in the `py` launcher) and re-run `py -3.13 -I verification/test_cli.py`. No silent fallback to another Python version was made, per `docs/akshay-core-review-2026-12-22.md`.
