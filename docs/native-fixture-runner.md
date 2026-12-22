# Native fixture-only runner

This is a separate evidence path for the exact project-authored two-file
Python greeting bundle, after explicit bundle import, native source assembly
and source-only package. It does not execute the original Python or change v1
job events. The legacy Verify/Export remains blocked for native-marked drafts.

- `fixture-plan greeting --workspace workspace` obtains a read-only approval
  digest bound to exact committed package/candidate, lock, Rust bytes, fixed
  expected stdout, pinned cached Rust image ID and protocol.
- `verify-fixture greeting --workspace workspace --plan-sha256 <digest> --approve`
  requires matching explicit approval. It will not pull images, use arbitrary
  source, mount host paths or use a configured remote Docker context.
- `fixture-status greeting --workspace workspace` checks the result against
  the committed package, plan, reservation and observed terminal identity.
  It launches nothing. This is local trusted-workspace evidence, not an
  authenticated external attestation.

Known local Docker daemon only; fresh empty Docker CLI configuration (no user registry authentication or proxy config); pinned cached image ID; create with network
none, read-only root, nonprivileged user, cap drop, no-new-privileges, 64 PID,
768 MiB and one CPU limit, writable bounded tmpfs; exact file bytes are streamed
to the container and hashed before locked/offline/frozen Cargo build. The fixed
binary is executed only in the container and compared to exact expected stdout.
A build artifact SHA-256 is observed, not exported. No original-app runtime
parity or general adapter claim.

The distinct exclusive fixture-run directory retains start, owned container
identity, terminal evidence and success result or failure. Docker client
timeouts are bounded; if outcome is uncertain, stop only the previously created
and inspected ID, then require terminal evidence. Successful terminal container
cleanup is not a force remove. Unknown or failed outcomes retain evidence and
never permit automatic retry or legacy job unlock. No raw child streams are
persisted in the report. Requires trusted workspace without hostile concurrent
writers and the pinned local Docker image; no fallback image or network pull.

Normal Rust tests cover plan/approval boundaries without container execution.
Opt-in `SOULFORGE_NATIVE_FIXTURE_TEST=1` exercises this exact known fixture.
No general native verification, artifact export or formal release approval.
## Local author evidence

The exact opt-in fixture integration test passed on the local Windows Docker
Desktop Linux engine with cached Rust 1.90 official image ID and repository
digest sha256:7fa728f3678acf5980d5db70960cf8491aff9411976789086676bdf0c19db39e.
Its explicitly approved fixture-plan SHA-256 was
5d834a5ed00daf57cbd4900327f70968d1765176813b52dbbea86aaf7f4344db.
The locked build and fixed executable exited 0; observed executable SHA-256
a8ca27f6f7afd019a8a3356ffaa08ab0c79f9143c2078c493faf88f413b988ce
and exact stdout SHA-256
a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9
matched the report. The output was Hello, SoulForge! with one terminating
newline. Owned terminal-state proof, removal of that exact stopped container,
independent absence check and read-only receipt comparison all passed. No
container was pulled, no host path mounted, and original Python was not
executed. This is one author fixture check, neither general behavior parity
nor release acceptance.
