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


## Local lesson evidence review (v0.1.3, provisional)

For a retained, current proposal, inspect the metadata review packet:

~~~text
soulforge lesson-review-plan JOB LESSON_ID --workspace WORKSPACE
soulforge record-lesson-review JOB LESSON_ID --workspace WORKSPACE --approve --review-sha256 HASH
~~~

The new packet has a distinct `lesson_review_plan` kind and authority
`none`. The digest identifies the exact local job location, revision,
proposal bytes and committed verification evidence. The canonical path
is hashed, never returned. The first command is read-only and refuses an
observed job writer lock. The second acquires the existing writer lock,
rechecks all evidence and the explicit digest, and appends an immutable
metadata-only receipt in `.soulforge/experience-reviews`. Repeating the
same acknowledged packet returns the same receipt; the v1 lesson list,
job revision, verification and strategy are unchanged. Receipt contents
and names are validated against retained proposals, with at most 16
receipts, and tampered or copied receipts fail closed. Leftover or
unexpected review entries require manual review, never automatic deletion.

Revoked, expired, stale or missing proposals, changed inputs, and review
digest mismatches are refused. An old acknowledgement may remain for
audit; it cannot be used to review an ineligible proposal. No free-form
lesson text, source/output content or raw path is written into the receipt.

This is a local evidence acknowledgement, **not** authorization to reuse
a lesson, proof of independent reviewer identity or causality, a shared
schema change, deletion approval, or a strategy activation mechanism.
The shared reuse, rollback, privacy-deletion and non-author review
requirements stay open.
