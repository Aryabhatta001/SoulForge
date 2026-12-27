# Native Linux greeting binary export

After approved exact native source, fixture verification and local evidence
export, inspect the new plan and explicitly approve its SHA-256:

    soulforge native-binary-export-plan demo
    soulforge export-native-binary demo --approve --plan-sha256 SHA
    soulforge native-binary-export-status demo

The separate plan binds the prior fixture result, evidence manifest, fixed
command, cached image, job revision and previously observed executable SHA-256.
The writer lock and exclusive reservation prevent concurrent/repeated export.
The same fixed Rust greeting is rebuilt offline/locked/frozen inside inspected
network-none Docker. Output is framed by the artifact hash line and exact
greeting, then bounded binary bytes (8 MiB maximum). The host checks the SHA-256
and Linux x86-64 ELF header; the rebuilt bytes must match the prior verified
artifact exactly. Only after terminal exit and no-force removal/absence are
proven may the exact bytes and final result be published locally. No host
execution, arbitrary source, Windows EXE, signing, installer or release.
Status rechecks prior evidence, fixed export file set, sandbox/cleanup result
and exact binary identity. Trusted workspace and Docker daemon remain required.
The old fixture protocols retain their fixed output and small stdout cap.

Observed 27 December 2026: exported 3,939,048 bytes, SHA-256
33a9c1084c878fa94b863431bb3eb348c0f5079dc093ce44b9430f7f129384dc
matching the earlier build. Export plan SHA-256
b7d75fed6153956da5ca92264d6cdf0a12ed7676f2fceab8c6bb53b5d80ef339.
The explicit regression tested missing approval, stale digest, lock,
destination reuse, altered binary and cleanup receipt, unexpected entries and
unchanged source/job journal. Container removal verified; disposable local
test artifact, not distributed or released.

The separately approved exact 20-pair [benchmark evidence](native-greeting-benchmark-2026-12-27.md)
covers the same binary SHA. It is supporting startup evidence, not a general
memory or application performance acceptance test.

After successful local binary export, the [bounded native repair fixture](native-bounded-repair.md) can reproduce one exact compiler failure and reviewed repair, requiring matching artifact hash and separate approval before running. Export and prior receipts remain immutable.

For the complete local exact fixture handoff, use the [integrated export workflow](native-handoff.md) after binary verification and bounded repair; it copies the reviewed bytes rather than executing them again.
