# Independent Reproduction Record — Current `main` (`0b722aa`)

- **Date:** 2026-12-25
- **Commit:** `0b722aa` (`0b722aaad8c79feb451d2c9bdde158a15702a454`, `main`, clean working tree at start)
- **Author:** Rehan (`@Rehan-503`)
- **Reviewer:** pending

## Environment

- `rustc 1.100.1 (20ddd0171 2026-11-25)`
- `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- `Python 3.14.10` (**note:** CI pins `3.13`; Windows CLI launches `py -3.13`)
- `node v26.15.1`

## Results (run in this session vs. not run)

| Check | Result | Who ran / source |
| --- | --- | --- |
| `cargo fmt --all --check` | Exit `0` | Run in this session |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Exit `0` (`2.62s`) | Run in this session |
| `cargo test --workspace --locked` | **`97` passed; `0` failed; `4` ignored** | Run in this session |
| `python3 -I verification/run_python_checks.py` | **`21/21` suites passed in `6.50s`** (`Python 3.14.10`, excludes `test_cli.py`) | Run in this session |
| `node verification/studio.cjs` (baseline before Phase 2 edits) | Passed (`Studio job, inventory, invalid input, contract, verification, IR, project, events and worker-outcome checks passed`) | Run in this session |
| Live Docker pair (`test_pipeline.py`, `test_cli.py` with `SOULFORGE_CONTAINER_TEST=1`) | **not run** (not pasted for current main; Docker not allowed in this agent session) | not run |
| GitHub CI (`gh run list --limit 5`) | **not run / could not check** (`gh` unauthenticated, `GH_RC=4`; not pasted) | not run |

### Rust test breakdown (`cargo test --workspace --locked`)

| Binary / Target | Passed | Failed | Ignored |
| --- | ---: | ---: | ---: |
| `soulforge` unittests (`src/main.rs`) | 16 | 0 | 0 |
| `tests/benchmark_report.rs` | 4 | 0 | 0 |
| `tests/bundle.rs` | 3 | 0 | 0 |
| `tests/compatibility.rs` | 2 | 0 | 0 |
| `tests/graph_plan.rs` | 2 | 0 | 0 |
| `tests/init.rs` | 2 | 0 | 0 |
| `tests/inventory_v2.rs` | 2 | 0 | 0 |
| `tests/native_assembly.rs` | 4 | 0 | 0 |
| `tests/project.rs` | 3 | 0 | 0 |
| `tests/protocol_acceptance.rs` | 7 | 0 | 0 |
| `tests/spec_plan.rs` | 2 | 0 | 0 |
| `tests/static_retry.rs` | 3 | 0 | 1 |
| `tests/validate.rs` | 8 | 0 | 0 |
| `tests/worker_capture.rs` | 0 | 0 | 3 |
| `soulforge-core` unittests (`src/lib.rs`) | 2 | 0 | 0 |
| `tests/contracts.rs` | 10 | 0 | 0 |
| `tests/project_store.rs` | 21 | 0 | 0 |
| `tests/worker_outcome.rs` | 6 | 0 | 0 |
| Doc-tests `soulforge_core` | 0 | 0 | 0 |
| **Total** | **97** | **0** | **4** |

### Comparison against Akshay's 95/95 ordinary Rust tests (`docs/combined-hard-test-2026-12-23.md`)

- **97 vs. 95 (+2 difference):** Explained by the two `#[cfg(unix)]` symlink tests that run on Linux and are not compiled on Windows:
  - `crates/core/tests/contracts.rs:181-183`: `file_reads_reject_symlinks`
  - `crates/core/tests/project_store.rs:527-529`: `native_import_and_journals_reject_direct_symlinks`
- **4 ignored tests:** `tests/static_retry.rs` (1 ignored) and `tests/worker_capture.rs` (3 ignored, explicit Python worker capture boundary fixtures).

This is a local reproduction record only — **not** an approval, acceptance, or release statement.
