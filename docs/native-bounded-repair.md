# Bounded native compile repair: exact greeting

After native source packaging, fixture verification, evidence export and exact
Linux binary export, inspect the separate two-attempt repair plan:

    soulforge native-repair-plan demo
    soulforge verify-native-repair demo --approve --plan-sha256 SHA
    soulforge native-repair-status demo

The plan binds the reviewed job revision, prior binary export, fixed broken and
reviewed Rust input hashes, expected E0308 diagnostic, pinned Docker image,
command digest, expected executable identity and a maximum of two attempts.
Under the job writer lock an exclusive new native-repair-run directory is
reserved. Only the fixed generated Rust greeting is compiled; the deliberate
type mismatch is introduced exclusively in disposable container tmpfs.

Attempt one runs locked/frozen offline Cargo with JSON compiler output. It must
exit 101, emit the expected coded E0308, and not leave an executable. The one
fixed reviewed correction is applied inside the sandbox after source hash
checks. Attempt two must build, match the earlier executable SHA and produce
the exact greeting with exit zero. There is no third attempt, provider call,
host source mutation, automatic retry or job state promotion. The host parses
the bounded diagnostic stream and requires exactly one E0308 with a primary
span in the fixed Rust file and an unsuccessful build-finished record; unrelated
or malformed diagnostics fail the final evidence gate. Sandbox, terminal state
and no-force cleanup/absence are checked before the repair diagnostic, receipt
and result are published. Status revalidates the prior export, exact file sets,
raw diagnostic and derived receipt. This is a trusted-local-workspace evidence
protocol, not authentication against hostile writers.

## Verified local observation, 27 December 2026

- Plan SHA-256: 043f03b9423e4f2ba3c8b2e4428f3729f6dd63b232fce85fe294ad4909470123
- Compiler diagnostic SHA-256: 80536aa3efc1debfddeb17c6b5272d5860e55cdc1672e34e6e9f46a38fb2ed84
- Actual compiler failure: E0308, exit 101; corrected attempt: exit 0.
- Matched executable SHA-256: 33a9c1084c878fa94b863431bb3eb348c0f5079dc093ce44b9430f7f129384dc
- Matched stdout SHA-256: a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9
- Cleanup receipt SHA-256: fb86bfb0e7e29faba47d75e78721905eb3a3726f2a40a39e0d41a4b9bb090d72

Full Rust workspace: 128 ordinary Debug + 128 ordinary Release passed, zero failures and six explicit opt-ins ignored per profile. Formatting and strict Clippy passed. The prior bundle Docker fixture plan and executable hashes remain unchanged. Explicit local integration test passed; stale/absent approval, held lock,
missing prior evidence, duplicate destination, altered diagnostic, repair and
cleanup receipts, and unexpected files are rejected. Committed journal and
source stay unchanged.

This closes only the fixed injected-failure repair observation for the exact
greeting, not general provider/worker repair, process-tree cancellation,
arbitrary application verification, user-approved release or milestone
acceptance.

After a successful bounded repair, [native handoff](native-handoff.md) consolidates the validated repair, binary and source/evidence receipts under one final human-reviewed export digest.
