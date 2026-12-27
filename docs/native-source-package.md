# Native single-job source-only package

This development feature applies only to the exact project-authored
single-job greeting assembled by assemble-greeting. It does not expand the
supported language or general adapter surface. The existing bundle package
workflow remains unchanged.

## Commands

    soulforge native-source-package-plan demo --workspace workspace
    soulforge native-source-package demo --approve --manifest-sha256 SHA --workspace workspace
    soulforge native-source-package-status demo --workspace workspace

Plan and status are read-only. Review the exact generated manifest and digest
before approving materialization. Approval is bound to the committed native
assembly revision, exact source snapshot, analysis, Rust draft, Cargo manifest,
lock, AppSpec, contract, and job manifest bytes. The local writer lock is
required for materialization; stale approval and preexisting destination are
rejected without replacement.

## Package layout

The package is separate from the draft, under
artifacts/job-demo/native-source-package:

    package-manifest.json
    job.json
    source.py
    analysis.json
    draft/Cargo.toml
    draft/Cargo.lock
    draft/app-spec.json
    draft/contract.json
    draft/src/main.rs

The version 1 manifest has state source_only_unverified_native_package and
authority none. The eight captured inputs each have byte length and SHA-256;
the report contains the exact serialized manifest SHA-256. Input files are
individually bounded to 128 KiB. The live committed native draft and lock/spec
fingerprints are revalidated before writing and after the captured copies.
All writes use new files or directories. A write failure may leave an
incomplete reserved destination; nothing is silently overwritten or removed.
Package status compares the exact file sets, contents and manifest against the
current committed job and rechecks the source identity.

The native draft itself now requires the exact five directory entries
(Cargo.toml, Cargo.lock, app-spec.json, contract.json and src) and the exact
one src entry (main.rs). Unexpected names, including build.rs, .cargo,
additional modules and target outputs, are rejected rather than ignored.
Reparse entries are also rejected; the check does not recursively walk extra
directories. This preserves a fixed reviewed build-input boundary for future
runner integration. This may invalidate an old exact native draft if a user
manually placed build outputs in it; preserve the files for investigation.

## Limits

No worker, compiler, Docker, dependency resolver or application is executed.
No verification or export event is appended, and no executable or archive is
created. The package is not signed, not behavior verification and not release
approval. The fixed-input checks are for a trusted local workspace and
cooperative writers, not an authentication or malicious filesystem sandbox.
General Verify/Export, broader native adapters, formal cancellation/resume,
and the shared release gates remain open.

## Verification (27 December 2026 IST)

Locked offline Rust workspace: 123 ordinary tests passed in Debug and 123 in
Release, zero failures and five explicit opt-ins skipped per profile.
The nine focused native assembly/package tests passed in both profiles.
Tests cover exact package bytes, approval/lock/destination rejection,
unexpected draft entries, package tampering and concurrent single-winner
publication. A separate actual CLI run using the previously reviewed native
Python 3.13.17 static analyzer imported the authorized greeting, assembled
its exact native draft, approved the resulting package plan and rechecked
all eight files. Manifest SHA-256
12d2f126382646054488eee1277ce14d62c4d8c40639f53f083910b4ef69627c;
committed revision 5 and journal unchanged by packaging. No imported program
or compiler ran. Formatting, all-target Clippy with warnings denied,
relative Markdown links and diff checks passed. The five existing worker
opt-ins were not separately rerun in this checkpoint.


The separate [native single-job fixture runner](native-single-fixture.md)
now consumes this exact package identity in an explicitly approved fixed
Docker test. The source-only package itself is still unverified source;
it is not rewritten or promoted by the separate test.
