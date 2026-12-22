# Proposed shared worker outcome handoff (v1)

Akshay, Rudra and Rehan can work against the same synthetic sample in parallel.
These are proposed responsibilities rather than team acceptance or a live
protocol negotiation. No production worker or Studio files are changed.

- **Rudra (worker):** reproduce `schemas/worker-outcome-handoff.json` for the
  fixture job. A future real run must use the native caller's issued IDs, not
  IDs copied from this sample. Existing stdout/stderr is not the v1 channel.
- **Akshay (Rust core):** the native inspection command matches the report's
  identifiers to independently supplied run/action and the observed job revision
  and unfinished action. It validates the committed source/artifacts and
  rereads the project. It does not establish an atomic snapshot, authenticate the
  caller/worker or authorize any state changes.
- **Rehan (Studio/verification):** mock the exact same inspection JSON. Show
  the job state and unfinished action distinctly from reported outcome. For a
  completed artifact candidate, display "candidate reported; verification pending".
  Match failures are errors, not a new state. A cancelled acknowledgement is
  "cleanup reported; termination unverified", never "job cancelled". Display
  `authority: none`; leave retry, unlock and approval actions outside this mock.

The sample expects the disposable imported job `fixture`, revision 2, with
an unfinished Analyze action (set up by the ordinary Rust integration test).
From that fixture's temporary directory, the equivalent command is:

```powershell
soulforge inspect-worker-outcome fixture handoff.json --workspace workspace --revision 2 --run-id 2d30397adb29400da1e98541bfc43b60 --action analyze
```

To reproduce without any worker execution:

```powershell
cargo test --offline --locked -p soulforge --test protocol_acceptance
```

Tests include the shared report, mismatched expected run and revision,
a cancellation report requiring its separately supplied request ID, and
byte-identical journal and lock checks. The handoff ends at read-only evidence.
Before real integration the team must agree on per-run channel/handshake,
caller-issued identifiers and request lifecycle, process termination proof,
artifact reconciliation, attempt budget, and explicit review decisions.
