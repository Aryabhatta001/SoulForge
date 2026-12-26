# Independent Reproduction Record — Commit `e1d4fd7`

- **Date:** 2026-12-22
- **Commit:** `e1d4fd7` (`Add reviewed SoulForge core foundations and roadmap evidence`, `main`, clean working tree at start)
- **Author:** Rehan (`@Rehan-503`)
- **Reviewer:** pending

## Environment

- `rustc 1.100.1 (20ddd0171 2026-11-25)`
- `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- `Python 3.14.10` (**note:** CI pins `3.13`, and Windows CLI launches `py -3.13`)
- `Docker version 29.10.2, build 57d3ebd50e` (daemon socket `/var/run/docker.sock` unavailable in this environment)
- `node v26.15.1`
- `git status --short` before run: clean (no output)

## Rust checks (`cargo fmt`, `cargo clippy`, `cargo test`)

### Formatting & Clippy

- `cargo fmt --all --check`: exit `0`
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: exit `0` (`Finished dev profile [unoptimized + debuginfo] target(s) in 0.08s`)

### `cargo test --workspace --locked`

| Binary / Target | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| `soulforge` unittests (`src/main.rs`) | 7 | 0 | 0 |
| `tests/benchmark_report.rs` | 4 | 0 | 0 |
| `tests/bundle.rs` | 3 | 0 | 0 |
| `tests/compatibility.rs` | 2 | 0 | 0 |
| `tests/graph_plan.rs` | 2 | 0 | 0 |
| `tests/init.rs` | 2 | 0 | 0 |
| `tests/native_assembly.rs` | 4 | 0 | 0 |
| `tests/project.rs` | 3 | 0 | 0 |
| `tests/protocol_acceptance.rs` | 7 | 0 | 0 |
| `tests/spec_plan.rs` | 2 | 0 | 0 |
| `tests/validate.rs` | 8 | 0 | 0 |
| `soulforge-core` unittests (`src/lib.rs`) | 0 | 0 | 0 |
| `tests/contracts.rs` | 10 | 0 | 0 |
| `tests/project_store.rs` | 21 | 0 | 0 |
| `tests/worker_outcome.rs` | 6 | 0 | 0 |
| Doc-tests `soulforge_core` | 0 | 0 | 0 |
| **Total** | **81** | **0** | **0** |

Raw `test result:` lines:
```text
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### "15 focused Release tests" & test names containing `"release"`

- `cargo test --workspace --locked -- --list | grep -i release`: **1 match**:
  ```text
  matching_cancellation_ack_does_not_record_cancellation_or_release_the_lock: test
  ```
  (This name refers to releasing a job *lock*, not a Release build.)
- `CONTRIBUTING.md`, `docs/days-3-7.md:212`, and `docs/roadmap.md:264-265` mention *"79 Rust Debug workspace tests and 15 focused Release tests"* (Cargo `--release` profile), **without listing which 15 test names** make up that subset. I cannot determine which 15 tests they are from the repository docs alone.

## Python & Studio checks

### Without `SOULFORGE_CONTAINER_TEST=1`

| Command | Result | Passed / Total | Skipped |
| --- | --- | --- | ---: |
| `python3 -I verification/test_worker.py` | OK (`2.345s`) | 7 / 7 | 0 |
| `python3 -I verification/test_pipeline.py` | OK (`0.027s`) | 12 / 13 | 1 (`test_real_bundle`) |
| `python3 -I verification/test_cli.py` | OK (`0.962s`) | 9 / 10 | 1 (`test_live_verify_export_and_persisted_evidence`) |
| `python3 -I verification/test_inventory.py` | OK (`0.248s`) | 6 / 6 | 0 |
| `python3 -I verification/test_providers.py` | OK (`0.001s`) | 6 / 6 | 0 |
| `node verification/studio.cjs` | OK | Passed (`Studio job, inventory, invalid input, contract, verification, IR, project and events checks passed`) | 0 |

### With `SOULFORGE_CONTAINER_TEST=1` (live Docker)

- `SOULFORGE_CONTAINER_TEST=1 python3 -I verification/test_pipeline.py -v`: **FAILED (`errors=1`, exit `1`)**.
  - 12/13 tests passed; `test_real_bundle` errored with:
    ```text
    ValueError: python:3.13-slim exited 1: failed to connect to the docker API at unix:///var/run/docker.sock; check if the path is correct and if the daemon is running: dial unix /var/run/docker.sock: connect: no such file or directory
    ```
- `SOULFORGE_CONTAINER_TEST=1 python3 -I verification/test_cli.py -v`: **not run** because the chained command stopped when `test_pipeline.py` exited `1` due to the unavailable Docker daemon.

## Read-only GitHub CI check

```bash
gh run list --limit 5
```
```text
To get started with GitHub CLI, please run:  gh auth login
Alternatively, populate the GH_TOKEN environment variable with a GitHub API authentication token.
GH_RC=4
```
- CI status for `e1d4fd7` **could not be checked** in this session (`gh` not authenticated).

## Expected vs. Actual

| Item | Akshay's report (`docs/roadmap.md:264-265`) | This reproduction (`e1d4fd7`) | Status |
| --- | --- | --- | --- |
| Rust workspace tests (Debug) | `79` passed | **`81` passed; `0` failed; `0` ignored** | +2 difference |
| "15 focused Release tests" | `15` passed | Exact 15 test names not documented; only 1 test name contains `"release"` (lock release) | **Cannot identify subset** |
| `cargo fmt --all --check` | Passed | Exit `0` | Match |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed | Exit `0` | Match |
| Python non-Docker suites + Studio | — | `test_worker` 7/7, `test_pipeline` 12/13 (1 skipped), `test_cli` 9/10 (1 skipped), `test_inventory` 6/6, `test_providers` 6/6, `studio.cjs` passed | Passed locally (Python `3.14.10`) |
| Live Docker suites (`SOULFORGE_CONTAINER_TEST=1`) | — | Run by Rehan, pasted by him: `test_pipeline.py` 13 tests OK, `test_cli.py` 10 tests OK, no skips (Python `3.14.10`, containers `python:3.13-slim` and `rust:1.90-slim`). Earlier agent sandbox lacked `/var/run/docker.sock`. | Passed (run by Rehan) |
| GitHub CI for `e1d4fd7` | — | Not rechecked (`gh` unauthenticated in agent session, `GH_RC=4`) | **Could not check** |

This is an independent local reproduction record only — **not** an approval or release-ready statement.

## Correction (2026-12-25)

1. **Docker availability:** The earlier "FAILED / not run" entries in the live Docker section above came from an agent sandbox without `/var/run/docker.sock`. Run by Rehan, pasted by him in his own terminal at commit `e1d4fd7` with `SOULFORGE_CONTAINER_TEST=1`:
   - `test_pipeline.py`: **13 tests OK**, no skips.
   - `test_cli.py`: **10 tests OK**, no skips.
   - Host Python: `3.14.10`; containers: `python:3.13-slim` and `rust:1.90-slim`.
2. **81 vs. 79 Rust tests explained by two `#[cfg(unix)]` tests** (not compiled on Windows):
   - `crates/core/tests/contracts.rs:181-183`:
     ```rust
     #[cfg(unix)]
     #[test]
     fn file_reads_reject_symlinks() {
     ```
   - `crates/core/tests/project_store.rs:527-529`:
     ```rust
     #[cfg(unix)]
     #[test]
     fn native_import_and_journals_reject_direct_symlinks() {
     ```
3. **Node / GitHub CLI:** `node --version` and `gh run list` were not pasted for `e1d4fd7`; marked **not rechecked**.
