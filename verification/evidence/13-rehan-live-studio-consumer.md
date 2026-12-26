# Live CLI-to-Studio consumer check (priority 03, v0.1)

- **Date:** 2026-12-26
- **Base commit:** `9ca2c21ea67d168ca3d17e813074056016ca7210` (`main`), plus the uncommitted `verification/studio_live.cjs` described here
- **Owner:** Rehan (`@Rehan-503`), Studio and verification
- **Reviewer:** pending (non-author review required)
- **Disposition:** evidence only. v0.1 stays **HOLD**. This is not contract approval, fixture licensing or release acceptance.

## Environment

| Item | Value |
| --- | --- |
| OS | Arch Linux x86_64, kernel 7.3.9-zen1 |
| Rust | rustc / cargo 1.100.1 |
| Node | 22.23.2 |
| Python | 3.13.17 (uv-managed, placed first on `PATH` as `python3`; system default is 3.14.10) |
| Docker | 29.10.2, images `python:3.13-slim`, `rust:1.90-slim` |

## What was checked

`verification/studio_live.cjs` runs the real native CLI (`target/debug/soulforge`) on a disposable workspace under the OS temp directory. It loads every JSON output into the unmodified `studio/index.html` file handler, using the same DOM stand-in as `verification/studio.cjs`. The check uses no hand-written Studio fixtures, and its expected text is typed independently of the producer.

| Stage | Real producer | Studio status shown |
| --- | --- | --- |
| Import | `status --json` | `greet / imported (rev 1)` |
| Import | `recovery-plan` | `greet / recovery plan / no_issue_observed` |
| Analyze | `status --json`, `analysis.json`, `ir`, `events` | `analyzed (rev 3)`, `greet / 1 entries`, `IR / 1 symbols`, `3 events` |
| Draft | `status --json`, `draft/contract.json` | `drafted (rev 5)`, `Draft contract / Review before approving` |
| Review | `attempt-plan`, `review-plan` | read-only, `authority: none`, "not approval" |
| Inventory v2 | Python `worker.py inventory`, then `inspect-inventory-v2` | `PROVISIONAL: inventory v2 contract not approved; authority: none` |
| Inventory v2 raw | `artifacts/job-greet/inventory.json` | rejected: `Choose a valid SoulForge job or report up to 16 MB.` |
| Approval gate | `verify` / `export` without `--approve` | CLI refuses (non-zero exit) |
| Verify (Docker) | `verify --approve` | `Recorded verification result / Passed`, then `verified (rev 7)` |
| Export (Docker) | `export --approve` | `exported (rev 9)`, `9 events` |
| Crash | CLI SIGKILLed during `analyze` (worker replaced by sleeping stub) | `crash / imported (rev 2)`, `Active action  analyze`, recovery `review_lock` |
| Crash, re-run | second `analyze` | refused: `job is locked; ...` |
| Crash, reported outcome | `inspect-worker-outcome` with shared handoff report | `candidate reported; verification pending`, committed `imported (rev 2)`, no "verified"/"approved" text |
| Crash, wrong run ID | `inspect-worker-outcome` | core rejects |
| Retry: spawn failure | `analyze` with no Python worker on `PATH` (real `NotFound`) | `[worker_spawn_failed]`, `budget / imported (rev 3)` |
| Retry: budget | 2 reviewed `retry-static` with the worker still missing | revisions 5 and 7; state stays `imported` |
| Retry: exhausted | 4th start, now with a working worker | refused: `static worker attempt budget exhausted`; state `imported (rev 7)` |
| Retry: Studio | `attempt-plan --max-attempts 3` | `Started  3`, `Failed  3`, `Remaining  0`, `Exhausted  true` |
| Retry: stale review | wrong revision, then wrong source digest | both refused: `differs from current job` |
| Retry: success | reviewed retry with a working worker | `recover / analyzed (rev 5)`; source bytes unchanged |
| Changed source | `status --json` after appending to `source.py` | CLI exit 1, `source changed`, no JSON; Studio shows no job |

The original source bytes (`03205cda…a75d5`) are unchanged after the full lifecycle and after the crash.

## Results

| Command | Result |
| --- | --- |
| `node verification/studio_live.cjs` | 28 passed, Docker stages SKIP (reported) |
| `SOULFORGE_CONTAINER_TEST=1 node verification/studio_live.cjs` | 30 passed (38 after the experience-ledger checks in evidence 16) |
| Mutation: temp copy of Studio renders committed state as `verified` | detected, check failed on the crash/committed-state assertion |
| Leftover processes (`sleep 60` stub) or temp workspaces after runs | none |

During an earlier manual run of the same flow, I checked these values independently:

- The verify `stdout_sha256` (`a4f65dc0…efe9`) equals `sha256("Hello, SoulForge!\n")`.
- `verified.zip` holds `src/main.rs`, `Cargo.toml`, `contract.json`, `verification.json`, `analysis.json` and `checksums.json`. All 5 entries listed in `checksums.json` match their SHA-256, and `src/main.rs` is byte-identical to the approved draft.
- The ZIP hash from that run, `dbc6151f…a5b5`, is recorded for that workspace only. Repeat runs were not compared for byte reproducibility.

The `--approve` flags were given by this test session on a disposable job. They show that the gate exists, not a human approval of a licensed fixture.

## Same-session baseline (commit `9ca2c21`, Python 3.13.17)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check`, `cargo clippy ... -D warnings` | pass (run on `fbda45e`; only docs/test changes since) |
| `cargo test --workspace --locked` | 97 passed, 0 failed, 4 ignored |
| `cargo test --workspace --locked -- --ignored` | 4 passed |
| `python3 -I verification/run_python_checks.py` | 26/26 |
| `python3 -I verification/test_worker.py` | 7 OK |
| `python3 -I verification/test_pipeline.py` / with `SOULFORGE_CONTAINER_TEST=1` | 13 OK (1 skip) / 13 OK |
| `python3 -I verification/test_cli.py` / with `SOULFORGE_CONTAINER_TEST=1` | 10 OK (1 skip) / 10 OK |
| `node verification/studio.cjs` | pass |

## Gaps and limits

- **Cancel and resume are not exercised.** The core has no runtime cancel or resume command, so there is nothing real for Studio to drive. The crash case only shows fail-closed state, lock retention and a reported-versus-committed split. Approved resume is an open Akshay item.
- **Studio cannot explain a changed-source failure.** `status --json` prints nothing on stdout when it fails, so Studio can only show its generic invalid-file message. A typed JSON diagnostic on failure would be a core/CLI change (Akshay).
- **Windows is not run.** The script picks `soulforge.exe` and `py -3.13` on Windows and skips the POSIX crash case, but it has not been run on Windows. I added it to CI only in the Linux `isolated` job.
- **The greeting fixture's licence is still not confirmed** (`verification/fixtures/README.md`).
- **Studio is read-only.** It has no buttons, so import, approval and export are driven by the CLI. A Studio-driven workflow would need a process boundary that doesn't exist yet.
