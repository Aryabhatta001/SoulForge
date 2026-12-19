# Day 2 — Draft contracts

Owner: Akshay Sharma, [@Akshay82480sharma](https://github.com/Akshay82480sharma).
Scope: the execution guide's Day 2 **draft contracts** work package for Rust/core.
These additions describe the existing version 1 formats; they do not mark the
foundation or Python CLI milestone as accepted.

## Acceptance criteria

1. Rust parses the existing version 1 job example and rejects path escapes,
   invalid IDs, changed permissions, missing/extra/duplicate fields and oversized files.
2. `soulforge validate schemas/example.json` works without Python on PATH and
   preserves the existing success message and failure exit code.
3. A typed behavior contract and draft JSON Schema describe the translator's
   version, target, expected output, evidence and source/draft digests.
4. `soulforge validate schemas/contract.json --kind behavior` checks the example
   without running either source program. Evidence output must concatenate to stdout.
5. Rust and the Python worker accept/reject the same 32 shared job cases, and
   the Python translator produces the shared greeting behavior example.
6. The existing workflow and live Docker export regression pass, and ownership
   records plus the daily TODO are included in the handover.

## Interfaces

The public Rust types live in `soulforge_core::contracts`. `JobManifest::new`
constructs a fixed-path analysis job; `from_json`/`read` validate versioned JSON.
`BehaviorContract::from_json`/`read` validate an existing translator draft.
Both serialize back into the existing interchange format.

- Job manifest: [schema](../schemas/job.schema.json), [valid example](../schemas/example.json),
  [invalid path example](../schemas/invalid.json), [shared cases](../verification/fixtures/job-manifests.json).
- Behavior: [draft schema](../schemas/contract.schema.json) and [greeting example](../schemas/contract.json).

Job files are limited to 4096 bytes and behavior files to 1 MiB. Readers require
regular files and reject direct symbolic links. Use a trusted workspace without
concurrent writers; this is not a general filesystem sandbox. Job IDs contain
1–48 ASCII lowercase letters/digits/hyphens/underscores, starting with a letter
or digit. Paths and permission order remain fixed as in the Python worker.

Behavior evidence has positive 32-bit source line numbers. Expected stderr is
empty and exit status is zero for this translation subset. JSON Schema covers
field structure; the Rust validator additionally checks the concatenated
evidence output. Digest formatting does not check file contents, authenticate
an author, record human approval or prove a Docker run passed.

The greeting fixture follows the repository's LF policy. Its example digests
refer to those exact bytes so a clean checkout produces the same contract.

## Handover and validation

Run the checks in [CONTRIBUTING.md](../CONTRIBUTING.md). Enable the existing
live test with `$env:SOULFORGE_CONTAINER_TEST = "1"` before running
`py -3.13 -I verification/test_pipeline.py` on Windows with the reviewed images.
Local Windows results:

- `cargo fmt --all --check` and Clippy with warnings denied passed.
- `cargo test --workspace --locked`: 13 tests passed, including validation with
  an empty PATH and all 32 shared job cases. The Unix symlink test is platform-specific
  and was not run on Windows.
- `cargo build --workspace --locked` passed.
- Python worker: 6 tests passed, including all 32 shared job cases.
- Python pipeline with `SOULFORGE_CONTAINER_TEST=1`: 10 tests passed, with the
  live Docker export enabled and no skipped tests. Archive checksums matched.
- Studio's existing smoke checks passed.
- The README and handover links resolve, and the two documented native
  validation commands accept their shared examples.

These are local author checks; GitHub CI and independent consumer review are
tracked separately from this result.

Rudraraj (@Rudrarajsinh-Rana) owns Python compatibility review and Rehan
(@Rehan-503) owns Studio review. The
new schema is a draft for those consumers; no independent approval is recorded.
The dated handoff ZIP preserves its earlier snapshot and is not regenerated.

Persistent job state and inventory IR are implemented in the
[Days 3-7 handover](days-3-7.md). Wider behavior support, repair, profiling,
repository licensing and the milestone release decision remain open. See
[TODO.md](../TODO.md) for the daily queue.
