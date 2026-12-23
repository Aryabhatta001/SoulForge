# SoulForge Combined Main Hard-Test Report (2026-12-23)

Snapshot: 652b49cc7c22a8d8064c26ea1c60188a57f92b1a, fast-forward from bcf844ae1eda6fae120d41d1d51bee78c0eb99db; GitHub main fetched from Aryabhatta001/SoulForge. Existing dirty primary checkout was not merged or changed. No commit, push, release or publication.

## Verified on Windows
- Cargo fmt check, Clippy --workspace --all-targets --locked --offline -D warnings: PASS.
- Full Rust workspace locked offline Debug 79/79; Release 79/79; debug workspace build PASS. No test failures.
- Python 3.13.14, all 21 standalone suites: 63/63; full native CLI Python integration suite: 10/10. Docker opt-in enabled with local cached python:3.13-slim and rust:1.90-slim. Existing isolated pipeline and CLI live fixture verify/export passed, using project greeting only.
- Node Studio viewer suite: PASS. Read-only DOM harness, not physical browser.
- Exact native two-file fixture additional opt-in: 1/1 PASS, stdout_sha256=a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9, artifact_sha256=a8ca27f6f7afd019a8a3356ffaa08ab0c79f9143c2078c493faf88f413b988ce; isolated network-none cached Docker image; not general parity or full verification/export.

## Additional combined hard checks
- 12 independent native CLI import/analyze/IR + worker inventory v2 + draft/status/events workflows, 4 workers, 12/12 complete in 2.68s on this run. Exact source digest, preserved v1 analysis, expected greeting, job state, sequence and separate artifact identities checked.
- 16 bounded 4-contender same-job duplicate imports: 16/16 races matched expected behavior; 16 accepted / 48 rejected, one imported event and exact source digest each. Temporary test workspaces only.
- Actual producer artifacts rendered in Studio DOM harness: 5/5 v1 outputs (status, IR, events, analysis, contract), including `combined-studio / drafted (rev 5)` and 5 events. Real generated v2 inventory safely rejected with standard invalid-file message, confirming documented consumer integration gap; no claim of v2 acceptance.

## Remaining acceptance gaps
- Latest main CI workflow still explicitly invokes worker/pipeline/CLI/Studio, not the new standalone runner; local execution of every suite here does not prove hosted CI runs every new suite. Recommend wiring full runner into CI without duplicating Docker work.
- Inventory v2 still lacks a dedicated Rust/Studio consumer contract; reconciled owner decisions required. Other new analyzer utilities have standalone checks, not generalized end-to-end conversion across every language.
- Bounded retry/cancel and process-tree termination, general native behavior verification/export, fixture provenance/license confirmation, full release sign-off remain open. No V1.0 claim.
- `git diff --check bcf844a HEAD` flagged trailing blank lines in 4 synthetic Studio JSON fixtures (minor formatting; not altered).
- This run tests a fixed main snapshot and synthetic/project fixtures, not arbitrary third-party code or unsupported live execution.

## Local CI coverage follow-up (unpublished)
- At the tested base commit, CI missed the new standalone analyzer suites. In the local review checkout only, both existing workflow jobs now invoke `verification/run_python_checks.py` in place of the separate worker/pipeline calls; existing CLI, Studio, Rust, and isolated Docker behavior is retained.
- Exact runner 21/21 PASS in each mode using Python 3.13.14: Windows-style opt-out (13.28s), cached Docker opt-in (14.99s). The opt-out pipeline intentionally skips its real-container case; opt-in passed it. `git diff --check` passed. Hosted CI is not yet run for this unpublished change.
- Workflow SHA256: 34584FDF258094CFA71913B74982C9834D35D34C4A87672B79BE280C0454930E.
