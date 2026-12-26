# Reviewed fresh-source recovery (development preview)

Use this only with an authorized input, a trusted local workspace and cooperating
native writers. It is a preparation step, not execution or in-place resume.

1. Run `status OLD --json` and `recovery-plan OLD`.
2. Review the revision and exact `source.sha256`. The recovery recommendation
   must be `use_fresh_job` or `review_failure`; `review_lock` is not eligible.
3. Run `recover-fresh OLD NEW --approve --revision N --source-sha256 EXACT_HEX
   --workspace workspace`. NEW must be a distinct unused job ID with no existing
   project or artifact destination.
4. Review the new imported job and preserve the old job for investigation. Before
   any further execution, independently establish that the original worker and
   descendants are no longer active.

The core reserves the existing native writer lock, rechecks revision and source
identity, and reads the exact bytes to be copied once. Existing locks are not
removed. The new job has only an Imported event, revision 1, matching source
identity, and no inherited artifacts or prior action attempts. The old journal,
source and residual outputs are not changed. In the event of a write failure a
partial new destination may remain; it is not adopted or overwritten.

The version 1 stdout receipt has kind `fresh_recovery`, old/new IDs and
revisions, source SHA-256, `previous_process_state: "unproven"` and
`execution_started: false`. It is an observation of successful import, not an
authenticated or separately persisted lineage record, worker outcome, proof of
termination, approval to execute, or shared consumer contract.

The focused CLI regressions cover an owned lock, missing approval, stale revision,
wrong digest, source tampering, the old or existing destination, preservation of
residual bytes and old journal, fresh imported state, rejection of a clean
job, and concurrent same-destination recovery of a recorded failure (one winner).
No imported source is executed.

General process-tree cancellation requires a reviewed OS containment mechanism
that establishes ownership before a worker can spawn descendants, bounded
termination and independent evidence of an empty owned group or job. Verify and
Export require distinct container cleanup evidence. Until then, same-job resume
and cancellation remain HOLD; never kill a process selected only by a stored PID.

## Author test evidence (26 December 2026)

Local candidate atop published main d3a7c3f. Locked offline full Rust workspace
Debug and Release each passed 104 ordinary tests, zero failures, four opt-in
cases ignored per profile. Three new exact recovery CLI regressions passed.
Formatting, all-target Clippy with warnings denied and diff checks passed.
No security certification, hosted CI, commit or push is claimed by this record.

## Windows process-tree containment design review (not implemented)

The pinned public [process-wrap 11.1.0 source](https://github.com/watchexec/process-wrap/tree/f0f2b1ce6ad7eb750b9c375af2594e423fe7bbd5)
is a candidate dependency (Apache-2.0 OR MIT). Its Windows std JobObject wrapper
creates the process suspended, assigns it to a Job Object, then resumes it;
it queries active-process count for terminal completion. This is a more appropriate
ownership mechanism than a process-name or PID sweep. However, the current
implementation uses a post-spawn setup stage; wrapper errors can occur after a
child exists, and one error cleanup path performs an unbounded child wait.
An interruption between suspended spawn and assignment is not proven contained.
Thus a wrapper spawn error must never be treated as the existing reviewed
no-child retry diagnostic. Do not introduce it into the runtime until a bounded
failure policy and exact dependency/lockfile review are complete. No third-party
code was built or executed in this review.

Prototype acceptance should use only inert, independently self-ending fixtures:
normal parent and descendant completion; parent exits before its descendant;
owned tree termination while an unrelated sentinel survives; setup-denial and
unknown-state classification; exact deadline and recovery-state preservation;
and separately observed behavior when the supervising process is interrupted.
Windows and Unix containment semantics must be independently verified. Container
processes are separate and require their own cleanup receipt.

## Direct-child cleanup follow-up

Analyze/Draft now install an ownership guard immediately after successful spawn,
before pipe extraction or reader creation. On early setup/polling exit it checks
and, only if still running, requests termination of the directly owned child and
polls for up to two seconds. An unknown wait status never authorizes a blind
kill, a terminal journal event or a retry. The existing sixty-second timeout
uses the same cleanup path. A self-ending fixture confirms early-exit cleanup;
there is still no descendant or container termination guarantee, nor same-job
resume. Third-party containment dependency integration is not included.

Final local follow-up verification: 105 ordinary Rust tests passed in each of
Debug and Release; zero failures and four ignored per profile. All four opt-in
static retry/capture/deadline CLI tests then passed separately in Debug,
including the actual sixty-second timeout fixture. Formatting, locked offline
all-target Clippy and diff checks passed. This is a development-preview
checkpoint, not a complete V1.0 or formal security acceptance.

## Later lineage extension (27 December 2026)

The original stdout receipt remains unchanged. New operations also persist
a separate local lineage record; see [fresh recovery lineage](fresh-recovery-lineage.md)
and the fresh-recovery-status command. Earlier receipts remain historical
observations, and missing lineage is not recreated or inferred.
