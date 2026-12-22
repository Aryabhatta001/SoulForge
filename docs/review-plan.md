# Native draft review data (v1)

Run against a tracked job with a committed draft:

    soulforge review-plan demo --workspace PATH

This is the Rust-owned review handoff for the 0.1 behavior-contract and review
stage. It reports the project identity, journal revision, current state, all
committed artifact hashes/sizes, the exact typed behavior contract, and the
expected stdout digest. It validates contract identity against committed
source and draft bytes and verifies that each evidence line lies in the
source line count. A previously committed verification, if present, is
reported separately and must match the expected stdout digest. A draft alone
never implies verification.

The reader refuses to create a plan for a job with an observed writer lock,
an unfinished action or no committed draft. It checks the project again
before returning a snapshot. No worker launches, no lock is acquired or
cleared, no job event is appended, no files are written. A plan is not proof of
behavior or approval of an artifact. Reviewers must inspect source and draft
and reconfirm current hashes; verify and export still require the existing
explicit approval flag. This does not make that flag revision-bound or
constitute a persistent approval system.

Studio consumption, worker protocol negotiation, and revision-bound approval
storage are separate handoffs needing consumer agreement.
