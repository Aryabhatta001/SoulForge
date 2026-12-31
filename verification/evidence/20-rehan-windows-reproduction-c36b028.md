# 20. Rehan: Windows reproduction of `c36b028`

**Reviewer:** Rehan (run with Kiro assistance)
**Code tested:** `c36b028` (merge of PRs #3 to #8, Akshay's v0.1.1 to v0.2 core work). Run from `8f5da96`, which only adds evidence 19 on top.
**Date:** 2026-12-31
**Result:** All Rust (including all 10 ignored tests), Python (including live Docker) and Studio checks pass on Windows, once two environment conditions are met (section 3). `verification/studio_live.cjs` still fails unmodified at the same retry step as in evidence 19.

## 1. Environment

Same machine as evidence 19: Windows 11 Home (build 10.0.26300), Rust 1.101.0 MSVC, Visual Studio Build Tools 2026, Python 3.13.17 via `py -3.13`, Node v24.18.0, Docker Desktop 29.10.2 (Linux engine, WSL 3.0.5.0).

Docker Desktop was reinstalled for all users during this run (section 3). Images present at the end:

| Image | Image ID |
|---|---|
| `rust:1.90-slim` | `sha256:7fa728f3678acf5980d5db70960cf8491aff9411976789086676bdf0c19db39e` |
| `python:3.13-slim` (tag pulled today) | `sha256:8ecf205d1da0963036b80808e1d91b2a92c6eb305ecf9e663b5b4934e33d0f1f` |
| `python@sha256:608ead88b4be5e5f73e861b3fc7cc07076c9565a907051140a252e4d7be36534` (pinned) | `sha256:608ead88b4be5e5f73e861b3fc7cc07076c9565a907051140a252e4d7be36534` |

## 2. Results

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt --all --check` | pass |
| Clippy | `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| Build | `cargo build --workspace --locked` | pass |
| Rust tests | `cargo test --workspace --locked` | **143 passed, 10 ignored** |
| Ignored Rust tests | `cargo test --workspace --locked --no-fail-fast -- --ignored` with the env vars below | **10/10 passed** (8 in the full run, the 2 differential tests in a rerun after pulling the pinned Python image) |
| Python suites | `py -3.13 -I verification/run_python_checks.py` | **28/28 suites** |
| Python CLI | `py -3.13 -I verification/test_cli.py` | 10 tests OK, 1 skipped (Docker) |
| Studio | `node verification/studio.cjs` | pass |
| Python suites, live Docker | `SOULFORGE_CONTAINER_TEST=1`, same runner | **28/28 suites** |
| Python CLI, live Docker | `SOULFORGE_CONTAINER_TEST=1`, `test_cli.py` | **10 tests OK, 0 skipped** |
| Studio live | `node verification/studio_live.cjs` | **fails**: 15 PASS without Docker, 25 PASS with Docker, then the retry step (section 4) |

Env vars used for the ignored run (both Python paths are the absolute `py -3.13` executable):

```
SOULFORGE_DIFFERENTIAL_TEST=1
SOULFORGE_DIFFERENTIAL_TEST_PYTHON=<absolute python 3.13 path>
SOULFORGE_NATIVE_FIXTURE_TEST=1
SOULFORGE_WINDOWS_CONTAINED_PYTHON=<absolute python 3.13 path>
```

Without `SOULFORGE_DIFFERENTIAL_TEST=1` the 2 differential tests fail on their first assertion, and `SOULFORGE_NATIVE_FIXTURE_TEST=1` is required by `native_assembly`. I found no doc listing these together.

Passing ignored tests: `authored_string_bundles_match_actual_python_and_rust_output`, `differential_mismatches_never_publish_a_result_or_export`, `different_supported_programs_verify_and_export_with_exact_evidence`, `reviewed_native_single_fixture_matches_expected_and_cleans_up`, `actual_contained_cli_cancel_preserves_residual_and_recovers_fresh` (Windows cancellation), `reviewed_retry_runs_the_real_static_greeting_worker`, `actual_cli_accepts_exact_limit_when_existing_completion_is_valid`, `actual_cli_oversized_streams_and_nonzero_exit_fail_closed`, `contained_static_cli_waits_for_descendant_without_inherited_capture_pipes`, `actual_cli_static_timeout_preserves_unfinished_start`.

## 3. Environment conditions found

These are not code failures. The core fails closed as designed, but a Windows reproducer needs to know both conditions.

1. **Docker Desktop must be installed for all users.** `crates/core` `fixture_runner.rs` (`docker_command`) only trusts `C:\Program Files\Docker\Docker\resources\bin\docker.exe` and `npipe:////./pipe/dockerDesktopLinuxEngine`, with no PATH search. With a per-user install (`%LOCALAPPDATA%\Programs\DockerDesktop`), the differential and native fixture tests failed with `known local Docker executable is unavailable` and `Pinned cached Rust image unavailable; no container created`. After reinstalling Docker Desktop for all users, the native fixture test passed.
2. **The pinned Python image is not the current `python:3.13-slim` tag.** `differential.rs` pins `PY_IMAGE = sha256:608ead88...`. `docker pull python:3.13-slim` now gives `8ecf205d...`, and the differential tests then failed with `Docker operation failed or exceeded bound`. Pulling `python@sha256:608ead88...` gave an image with exactly that ID, and both differential tests passed. The legacy Python suites and `test_cli.py` passed with the current tag.

## 4. `verification/studio_live.cjs`

Unchanged from evidence 19. The step `retry: spawn failure keeps committed state` expects `analyze` to fail with `PATH=<empty dir>`, but on Windows the CLI still finds `C:\Windows\py.exe` and exits 0. The script was not modified, and the TODO item to run it on Windows before adding it to Windows CI stays open.

## 5. For Akshay

- Document the all-users Docker Desktop requirement for the fixture runner on Windows, or decide whether a per-user install should be supported.
- Document how to obtain the pinned Python image (`docker pull python@sha256:608ead88...`) next to `docker pull python:3.13-slim`, since the tag has moved.
- List the opt-in env vars for the ignored tests in one place.
- Decide how `studio_live.cjs` should force `worker_spawn_failed` on Windows.
