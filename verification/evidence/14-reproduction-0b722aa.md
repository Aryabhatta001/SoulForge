# Independent reproduction of pinned core commit `0b722aa`

- **Date:** 2026-12-26
- **Commit reproduced:** `0b722aaad8c79feb451d2c9bdde158a15702a454` (Akshay Sharma, 2026-12-23, "Synchronize core integration documentation and verification status"). This is the main commit pinned in `SoulForge_Rehan_Remaining_Work_to_V1.0.pdf`.
- **Reproduced by:** Rehan (`@Rehan-503`). This run is independent of Akshay's combined checkpoint, which is not used as evidence here.
- **Reviewer:** pending
- **Disposition:** reproduction **PASS on Linux** for the checks listed. Windows is **not reproduced**, and that is required before release. v0.1 stays **HOLD** for the other gates.

## Method

1. Extracted the exact tree into a clean directory, without the working tree, local build output or Git state: `git archive 0b722aa | tar -x -C /tmp/repro-0b722aa`.
2. Built with a separate `CARGO_TARGET_DIR=/tmp/repro-0b722aa/target`, so no cached artifacts from `main` were reused.
3. Put Python 3.13.17 first on `PATH` as `python3`.

## Environment

Arch Linux x86_64 (kernel 7.3.9-zen1), rustc/cargo 1.100.1, Node 22.23.2, Python 3.13.17, Docker 29.10.2 with `python:3.13-slim` and `rust:1.90-slim`.

## Results

| Command (run in `/tmp/repro-0b722aa`) | Result |
| --- | --- |
| `cargo fmt --all --check` | PASS |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS |
| `cargo test --workspace --locked` | PASS, 97 passed, 0 failed, 4 ignored |
| `cargo test --workspace --locked -- --ignored` | PASS, 4 passed |
| `python3 -I verification/run_python_checks.py` | PASS, 21/21 suites (this commit's runner has 21; current main has 26) |
| `python3 -I verification/test_worker.py` | PASS, 7 tests |
| `python3 -I verification/test_pipeline.py` | PASS, 13 tests, 1 skip (Docker) |
| `python3 -I verification/test_cli.py` | PASS, 10 tests, 1 skip (Docker) |
| `SOULFORGE_CONTAINER_TEST=1 python3 -I verification/test_pipeline.py` | PASS, 13 tests, 0 skip |
| `SOULFORGE_CONTAINER_TEST=1 python3 -I verification/test_cli.py` | PASS, 10 tests, 0 skip |
| `node verification/studio.cjs` | PASS (this commit's Studio checks: job, inventory, invalid input, contract, verification, IR, project, events, worker-outcome) |
| Current main's `verification/studio_live.cjs` with `SOULFORGE_BIN` set to this build, Docker on | PASS, 24 checks. Current Studio still consumes this commit's real CLI output (see `13-rehan-live-studio-consumer.md`) |

## Not covered

- **Windows:** the `py -3.13` launcher path and the Windows test count are not reproduced. An earlier Windows run recorded 79 Rust tests, against 81 on Linux at that time, because two tests are Unix-only.
- **Hosted CI:** I didn't check GitHub Actions for this commit; `gh` isn't authenticated here.
- **Clean machine:** this host already had Docker images and toolchains cached. A clean-machine install belongs to 0.9.2.
- **Licences:** a passing reproduction doesn't establish fixture licences or approve the contracts.
