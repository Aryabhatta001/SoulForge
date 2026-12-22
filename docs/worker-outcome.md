# Draft worker outcome protocol v1

This is an Akshay-owned contract and Rust validation endpoint. It does not
change the Python worker, the existing worker command, the job/event schema,
or the approval checks. No current worker is assumed to emit the new record.

## Verify the fixture locally

```powershell
.\target\debug\soulforge.exe validate schemas/worker-outcome.json --kind worker-outcome --json
```

The [fixture](../schemas/worker-outcome.json) is a synthetic draft failure,
not a live job. The [schema](../schemas/worker-outcome.schema.json) describes
the JSON envelope. The Rust reader bounds files to 4 KiB and rejects unknown
fields and versions. Diagnostic data uses a small enum and an optional,
positive source line. Exact integral JSON spellings such as `1.0` and `1e0`
are accepted like `1` and serialize as the canonical integer. There are no raw
output, command, path, message, or traceback fields.

## Identifiers and terminal outcomes

A future native caller must generate the run ID before launching a worker.
The worker report binds to that exact job, run and action. Run and cancellation
request IDs are 32 lowercase hexadecimal characters. A caller must independently
match these IDs; Rust exposes `ensure_identity` and `ensure_cancellation_request`
for that check.

| Outcome | Worker-side report | Separate native-side verification |
| --- | --- | --- |
| `completed` | A candidate artifact for analyze/draft/export, or a verification report for verify. | Observe successful exit, verify artifacts and the immutable input, publish a committed event once. |
| `failed` | Safe diagnostic code, residual output observation, and retryability advice. | Keep the last committed state and inspect output ownership. Never start a retry based on the report alone. |
| `cancelled` | Echo a previously issued request ID and acknowledge owned-child cleanup. | Match the active request and observe actual owner process/child termination. Reconcile artifacts before unlocking or recording cancellation. |

Retryability values are advisory: `not_retryable`, `after_review`, or
`unknown`. Acknowledgement means a worker reports it completed cleanup; it
cannot attest to its own exit, transfer lock ownership, or authorize removing
partial output. Verify that a report was delivered through the negotiated
per-run interface. Do not parse existing stdout/stderr as protocol envelopes.
No retry budget, cancellation, or release behavior changes in this draft.

## Offline non-promotion acceptance gate

```powershell
cargo test --offline --locked -p soulforge --test protocol_acceptance
```

The tests use the actual native CLI with Python absent from PATH and only
temporary, trusted synthetic records. Matching completion cannot promote
partial output or override a changed-input check. A matching cancellation
acknowledgement cannot journal cancellation or release the writer lock. Source
and journal checks remain authoritative even when a report validates.

This gate does **not** test successful worker execution, actual cancellation,
automatic retries, or export approval. Keep those false until there is an owned
run, a verified terminal process result, artifact reconciliation and the
required review. For integration, record the input hash, issued run ID and
action, worker/channel identity, observed process result, artifacts and
journal revision before making a transition. For cancellation, also record
the issued request ID and independently observed owned-child termination.

## Integration and milestone gates

- Agree on a versioned per-run channel, an explicit handshake and capability
  discovery, and safe diagnostic-code mappings with the worker and consumers.
- Keep typed build diagnostics and behavior evidence separate. Test using a
  licensed, trusted fixture, reviewed approval, and local isolated execution.
- Before implementing retry or resume, settle attempt budgets, idempotence,
  ownership and termination proof, immutable input checks, and committed vs
  partial artifacts. Test interruption, exhaustion, and safe resume.
- Fixture authorization, consumer review, runner trust, live behavior and
  benchmark evidence, and a release decision still belong to the execution
  guide's acceptance gates. A parser or fixture passing does not close them.
