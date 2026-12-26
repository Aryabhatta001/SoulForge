# Native approved fixture assembly

`assemble-greeting` is a bounded first native reconstruction capability,
**only** for job `demo` with the exact shipped greeting source, committed
v1 inventory, and exact `schemas/app-spec.json`. It is not a general Python
translator, patch applier or proof of arbitrary AppSpec support.

Review `spec-plan demo schemas/app-spec.json` on an analyzed job. After a
human approves that exact source/spec and revision, the native command is:

```powershell
soulforge assemble-greeting demo schemas/app-spec.json --workspace workspace --revision REV --source-sha256 SOURCE_HASH --spec-sha256 SPEC_HASH --approve
```

Replace the placeholders from the exact read-only inspection. The command
rechecks all identities under the existing exclusive writer before recording
Draft start; stale revision, mismatched bytes, missing explicit approval,
unresolved action or existing output/lock cannot start assembly. It writes a
fixed Rust program, zero-dependency Cargo.toml, fixed Cargo.lock v4, the exact
AppSpec and behavior contract without launching any process. It commits the
existing v1 Draft event only after checking output. On a write failure it
records failure and preserves partial output; it does not retry or force
unlock. A subsequent successful invocation is never inferred.

The v1 artifact set remains Rust, Cargo and contract. The committed Cargo
manifest includes exact native source/spec/lock hashes and approval revision;
the Rust reader additionally checks the actual lock, spec and fixed files
and corresponding draft-event sequence on replay. The marker is not an
externally authenticated approval proof or authority to adopt a legacy draft.
Legacy v1 jobs retain their original integrity rules; native-marked legacy
drafts cannot be adopted as approvals.

A separate explicit human review is still required before verify or export.
This command does not execute the source, Rust, Docker or Cargo, generate new
dependencies, sign, export or release. Actual approval workflow for arbitrary
specs, producer-patch path contracts, dependency policy and lock-aware
verification/export still require agreed team integration and independent
fixtures. Offline ordinary native assembly checks use the exact known shipped
fixture only: `cargo test --offline --locked -p soulforge --test native_assembly`.

Legacy Verify and Export explicitly refuse native-marked drafts before worker launch. Lock-aware Verify/Export remains deferred; no approval is inferred from assembly.

## Later source-package extension (27 December 2026)

The fixed native draft now rejects additional file names and reparse entries
in draft and draft/src. The [native source package workflow](native-source-package.md)
copies reviewed source/report bytes into a separate destination without a
worker, compiler or application launch. Existing general Verify/Export
restrictions remain unchanged.
