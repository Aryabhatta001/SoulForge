# 19. Rehan: Windows reproduction of `a0a4561`

**Reviewer:** Rehan (run with Kiro assistance)
**Commit tested:** `a0a4561` on `main` (clean tree, equal to `origin/main`)
**Date:** 2026-12-31
**Result:** Rust, Python (including live Docker) and Studio pass on Windows. `verification/studio_live.cjs` does **not** pass unmodified on Windows (one Linux-only assumption, details below).

## 1. Environment

| Item | Value |
|---|---|
| OS | Windows 11 Home (build 10.0.26300), 15.3 GB RAM |
| Git | 2.55.0.windows.2 |
| Rust | rustc/cargo 1.101.0, `stable-x86_64-pc-windows-msvc`, rustfmt + clippy |
| C++ toolchain | Visual Studio Build Tools 2026 (C++ workload) |
| Python | `py -3.13` = 3.13.17 (installed side by side with 3.14.6, which stays the default `python`) |
| Node | v24.18.0 |
| Docker | Docker Desktop 29.10.2, Linux engine, WSL 3.0.5.0 |
| Images | `python:3.13-slim`, `rust:1.90-slim` |

The Linux evidence (14) used Rust 1.90. This run used 1.101.0 with `--locked`.

## 2. Results

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | pass |
| Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| Build | `cargo build --workspace --locked` | pass |
| Rust tests | `cargo test --workspace --locked` | **95 passed, 4 ignored** |
| Ignored Rust tests | `cargo test --workspace --locked -- --ignored` | **4/4 passed** (65 s) |
| Python suites | `py -3.13 -I verification/run_python_checks.py` | **28/28 suites** (9.9 s) |
| Python CLI | `py -3.13 -I verification/test_cli.py` | 10 tests OK, 1 skipped (Docker) |
| Studio | `node verification/studio.cjs` | pass |
| Python suites, live Docker | `SOULFORGE_CONTAINER_TEST=1`, same runner | **28/28 suites** (15.1 s) |
| Python CLI, live Docker | `SOULFORGE_CONTAINER_TEST=1`, `test_cli.py` | **10 tests OK, 0 skipped** |

Windows runs 95 ordinary Rust tests; the Linux figure of 97 includes 2 `#[cfg(unix)]` symlink tests.

## 3. `verification/studio_live.cjs`

Unmodified, it fails on Windows in the step `retry: spawn failure keeps committed state` (`assert.equal(r.code, 1)`, got 0), both without and with Docker. Steps before it pass (15 PASS without Docker, 25 PASS with Docker, including Docker verify, lessons and export).

**Cause (reproduced with the real CLI, not the test):** the test simulates a missing worker with `PATH=<empty dir>`. On Windows the CLI still finds `py.exe` because Rust's `Command` also searches the Windows system directory, and `py.exe` is in `C:\Windows`. With an empty PATH, `soulforge analyze` exited 0 and the job reached `analyzed`. No product defect was observed. The test assumption holds only on POSIX.

**Remaining steps:** a temporary copy of the script with only the bounded-static-retry block (`// Bounded static retry` up to `// Multi-file (v0.2)`) skipped, run once and then deleted, passed everything else:
- without Docker: 21 PASS
- with Docker: 31 PASS

Both runs also SKIP the crash-during-analyze block (POSIX only, already skipped by the script). The bounded static retry and budget behavior are therefore **not verified on Windows**. They remain covered by the Rust tests (`static_retry`, ignored `worker_capture`).

## 4. Observations

- `verified.zip` SHA-256 differed between two Windows runs (`d34cbfb1...`, `9aec9fc0...`). Not investigated; ZIP content or timestamps may differ per run. Do not use it as a cross-run constant.
- Scripts and raw logs were run from `%TEMP%\sfwin`, not committed.

## 5. Open decision

How to make the retry steps in `studio_live.cjs` Windows-compatible (for example a platform-specific way to force `worker_spawn_failed`, or an explicit Windows SKIP like the crash block), then add `studio_live.cjs` to the Windows CI job. Not changed here.
