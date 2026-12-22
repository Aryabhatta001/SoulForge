# Project-local experience proposals (V0.1.3 foundation)

`record-lesson JOB FILE --revision N --proposal-sha256 HASH --approve` is an
explicit approval to **retain typed proposal metadata**, never to promote a
lesson or modify strategy. The v1 object includes job/revision, exact source,
Rust and verified stdout hashes, the matching committed verification event
revision and SHA-256 of its journal bytes, independent lowercase 32-hex event
and lesson IDs, bounded strategy version ID, a fixed lesson-kind enum
(preserve verified output, review before retry, preserve input/lock), and
absolute UTC epoch milliseconds for expiry (future, at most 90 days).
No free-form source, prompts, logs, paths, credentials, or stderr fields are
accepted. Evidence links are provenance only, not proof that the proposed
lesson caused a measured outcome.

Under the existing job writer the native CLI checks the current committed
verification and exact evidence/proposal digest. It publishes once into
`.soulforge/experience` in that specific job directory. Exact duplicate
proposal is idempotent, different bytes under the same event/lesson ID are
rejected, and at most 16 proposals are retained. No auto deletion, migration,
cross-project access or job-state/verification changes occur.

`list-lessons JOB` exposes only typed metadata and status:
proposed, stale, expired or revoked. The current source/artifact/verification
revision is rechecked. `revoke-lesson JOB ID --proposal-sha256 HASH --approve`
appends a digest-bound revocation without deleting proposal evidence; no
proposal can be promoted by that action. Records are content-hashed and
revocation bytes checked on read; unfinished temporary publications are not
presented. Retention limits block additional storage instead of deleting data.

Actual independently approved reuse, applicability semantics, privacy deletion
policy, strategy version registry, held-out experiments, rollout and rollback
still require Rudra/Rehan agreement, two non-author reviewers and frozen
verification gates. This ledger does not execute or retrieve lessons for
generation, and a user flag is not a multi-party lesson approval.
