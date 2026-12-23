# Proposed attempt-budget inspection (v1)

`soulforge attempt-plan JOB --action analyze --max-attempts 3 --workspace workspace`
reports an explicit caller-selected inspection budget (1–32). It counts committed
starts for that action over the **same tracked job lifetime**, including an
unfinished start, and separately counts successful and failed events. Starts
consume the observed budget regardless of result. Adopted legacy history can be
incomplete; no cross-job budget is inferred. A different requested budget is
only a new projection, never a persisted or authorized retry policy.

The report includes source hash, revision, state-transition eligibility, and
conservative observed blockers (writer lock, unfinished action, uncommitted output,
exhaustion, invalid state for that action, and the outstanding protocol/review).
It does not emit raw failure content. The committed journal and artifact
identities are checked, with rereads to detect changes; this is not an atomic
snapshot, an authenticated outcome, or proof that a process has terminated.
`authority: none` is unconditional. The command never runs, cancels, retries,
unlocks, approves, changes job state or adopts partial files.

The worker producer and Studio may consume the read-only JSON alongside
[shared worker handoff](shared-worker-handoff.md). Real retry budget enforcement
still requires agreed caller-issued run IDs, trusted worker protocol, actual
process termination and artifact reconciliation evidence, review/approval
policy, and monotonic budget persistence. The existing worker commands do not
consult this draft report.

Offline ordinary CLI fixture:
`cargo test --offline --locked -p soulforge --test protocol_acceptance`.

Current implementation note: the separate [static retry gate](static-retry-2026-12-23.md) enforces a fixed three-start cap only for narrowly eligible Analyze/Draft no-child failures with exact revision/source approval. This inspection report remains read-only and never grants runtime authority. Authenticated general worker lifecycle and cancellation remain open.
