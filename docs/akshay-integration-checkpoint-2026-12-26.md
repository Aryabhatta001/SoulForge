# Akshay local integration checkpoint — 26 December 2026

Base remote main `a0a4561`; local merge `6808278` retains Akshay's own CLI
redesign at `443ed44` and all recent team commits. Original dirty checkout
was not overwritten. Scope: Akshay Rust core/CLI, tests and project docs.

## Verified on the Windows host

- Rust formatting and Clippy (workspace, all targets, locked/offline): PASS.
- Rust ordinary workspace tests: 101 passed each Debug and Release, zero
  failed, four ignored each (explicit worker integration tests not rerun).
- Python 3.13.14 standalone runner: 28/28 suites passed; Docker disabled.
- Native CLI lifecycle: 10 tests run, 9 passed, 1 Docker skip.
- Studio static harness, including 32 shared manifest cases: PASS.
- Exact owner-confirmed fixture inputs: 18/18 SHA-256 matches; see
  `akshay-fixture-reconciliation-2026-12-26.md`.

## Windows live Studio harness — incomplete

`node verification/studio_live.cjs` passed through original-source integrity,
with separate expected Docker and POSIX crash skips. It then stopped at
`retry: spawn failure keeps committed state` because the test expects the
empty PATH to prevent `py` from launching; on this Windows host the native
launcher was still found, exit 0, and the disposable job's third journal event
was a successful analysis. No actual spawn failure occurred. This does not
establish the budget path or full Windows Studio acceptance. Existing Rust
retry regressions passed; the harness fixture needs a reliably missing child
on Windows. Upstream CI currently runs this live harness only in the Linux
isolated job. Rehan-owned harness and Studio files were not changed.

## Remaining gates

Core producer status diagnostic and optional graph-edge envelope are locally
verified; consumer review/display remains pending. Resource v2 is a proposal,
not implemented or accepted. General worker cancellation, resume,
lock-aware Verify/Export, multi-file/adapters, experience reuse, actual matched
resource evidence, independently reviewed shared contract, teammate provenance,
release packaging and final release approval remain open. Formal v0.1 and V1.0
remain HOLD. No actual new live Docker test, security sign-off or release tag.
