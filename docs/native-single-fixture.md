# Native single-job fixture verification

Scope: project-owned native greeting only, after exact assembly and native
source-only package. This is not a general application runner.

## Commands

    soulforge native-fixture-plan demo --workspace workspace
    soulforge verify-native-fixture demo --approve --plan-sha256 SHA --workspace workspace
    soulforge native-fixture-status demo --workspace workspace

The v2 plan has no execution authority. It binds job revision, exact source
package manifest, all three generated Cargo build inputs, fixed expected
stdout, exact command hash, pinned cached image, and a distinct protocol.
The same reviewed digest and explicit approval are required under the
existing cooperative writer lock. Only the compiled-in greeting Cargo
manifest template, lock and Rust main are streamed; no original Python or
arbitrary file is executed. The previous bundle protocol is unchanged.

The run directory is artifacts/job-demo/native-fixture-run. It reserves an
exclusive new directory. The sandbox is inspected before start; the
network is disabled, root read-only, non-root user, limited CPU/PIDs/memory,
no host mounts, capabilities dropped and no image pull. Cargo builds
offline/locked/frozen, and the exact stdout, exit code and executable hash
are checked. Only the owned exited container is removed, and its absence
is separately checked. The final result binds the plan, actual sandbox and
cleanup receipts. Bad or incomplete evidence is retained, no automatic retry.
Read-only status rechecks the live package and all receipt identities.
No v1 journal transition, executable export or authentication against
hostile workspace/daemon writers is implied.

## Local evidence, 27 December 2026

Focused native assembly/package/verification: 10 ordinary tests pass, and
one separately enabled exact native fixture test passes. The prior bundle
fixture regression also passes including its actual bounded Docker run,
with unchanged plan SHA-256 7c5edd5597f80133d90ef2a06d9886752df92eab614b81c0a5e32c0c4a79a5d7
and artifact SHA-256 a8ca27f6f7afd019a8a3356ffaa08ab0c79f9143c2078c493faf88f413b988ce.
Single-job observed SHA-256:
- Plan b8e49d6f361d39841b4e21d0f01b2637c3d5db72f4a8abd28ad9d9a28f8ada6a
- Artifact 33a9c1084c878fa94b863431bb3eb348c0f5079dc093ce44b9430f7f129384dc
- Stdout a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9
- Sandbox receipt 67c12a8660ac7a1bbba65cf3d58d42f7249957c6ba24877744d1daddf86b090f
- Cleanup receipt 53a1c010a0959e38ec192bb9bad83838f0b2b340f8159122f678cb3447334b78

Both fixtures matched fixed stdout and exit zero, with exact removal and
absence independently observed by the runner. Status rejected altered
receipts even when outer digests were recomputed. Source, package, and job
journal were not changed by execution. These are disposable local test
observations, not retained externally authenticated attestations. Only the
generated Rust candidate was executed. No new release or milestone acceptance.

Full locked offline Rust workspace: 124 ordinary tests passed in Debug and
124 in Release, 0 failures and 6 explicit opt-ins ignored per profile.
The new single-job opt-in and the existing bundle runtime branch were
run separately and passed. Formatting and all-target Clippy with warnings
denied passed. Other worker opt-ins were not rerun in this checkpoint.

## Separately approved original Python parity (27 December 2026)

Akshay approved execution of the exact project-authored single-file
verification/greeting.py in a pinned local Docker sandbox; permission does not
cover arbitrary imported user code. Original source SHA-256
03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5
matched the owner-confirmed fixture record and was unchanged after the run.
The cached Python image was sha256:608ead88b4be5e5f73e861b3fc7cc07076c9565a907051140a252e4d7be36534.
The exact bytes were streamed via stdin to isolated Python -I -B, with
network none, root read-only, non-root user, all capabilities dropped,
no host mounts, 32 PID limit, 128 MiB memory and half CPU. No image pull
or arbitrary source execution. Actual pre-start sandbox was inspected.
The owned container 032f3bb25f116dba861517cca6790207520214bfada814be1986d2d4e92712e1
exited zero, was removed without force, and absence was confirmed.

Original output bytes 48656c6c6f2c20536f756c466f726765210a (Hello, SoulForge!
plus LF) had SHA-256 a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9;
stderr was empty and both original and generated Rust observations exited zero.
The original sandbox receipt SHA-256 was
e8532891183ba41ff179ccabeb2d78eb544c66dd19a0ee2cf2a9a601ac4483ec
and cleanup receipt SHA-256
4c91c5c2f5ea7f9740d4ec583107fafa9635c569a4a1e5ad56b1254187dcd799.
Local exact original/Rust stdout, stderr absence and exit-code parity: PASS.
These observations are separate from native runner protocol, not integrated
general differential verification, resource evidence, executable export,
independent acceptance, or release. No new source code change was needed for
this one-off parity observation.

A separate [local evidence export](native-evidence-export.md) can package the fixed source and validated native runner receipts after explicit digest approval. It is not execution, binary publication or formal acceptance.
