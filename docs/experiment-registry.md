# Experiment proposal registry (V0.9.1 foundation)

`record-experiment JOB FILE --revision N --proposal-sha256 HASH --approve`
retains a typed proposal scoped to this project's current retained **proposed**
lesson identifier and digest; the flag approves metadata storage only.
The fixed shape includes job/revision, experiment ID, lesson ID/hash,
current/candidate strategy version IDs, explicit rollback target equal to the
current strategy, 2–16 distinct proposed held-out fixture SHA-256 identities
(excluding the current source hash), selected resource metric, minimum
improvement and tolerated regression in integer basis points. Those supplied
held-out hashes are **not verified provenance** and no test result is inferred.

The local `.soulforge/experiments` store uses exclusive job writer,
create-new/hard-link publication, exact digest, bounded eight proposals, and
idempotent identical replay. Different content for the same identity is
rejected. `list-experiments JOB` returns only proposed/stale/withdrawn records;
stale scope or lesson revocation automatically prevents it being shown as a
current proposal. `withdraw-experiment JOB ID --proposal-sha256 HASH --approve`
records a digest-bound withdrawal without deleting evidence or changing any
strategy. The rollback target is provenance for a future reviewed activation,
not a real rollback of an active strategy.

No experiment execution, actual learner, automatic retrieval, strategy change,
promotion, or frozen test modification occurs. Rudra must supply grounded
proposal/lesson semantics and Rehan must independently verify held-out
performance and correctness; both non-authors must approve consequential
promotion and real rollback. V0.9.1 remains not accepted.
