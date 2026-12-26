# Fresh recovery lineage (development preview)

New recover-fresh operations create a bounded, write-new local record under
the newly reserved job. No changes are made to the original job beyond its
temporary cooperative writer lock. The old source, journal and outputs remain
unchanged. The existing version 1 stdout recovery receipt and Imported event
schema remain unchanged.

    soulforge recovery-plan OLD --workspace workspace
    soulforge status OLD --json --workspace workspace
    soulforge recover-fresh OLD NEW --approve --revision N --source-sha256 SHA --workspace workspace
    soulforge fresh-recovery-status NEW --workspace workspace

The last command is read-only. It returns authority none, original and current
revisions, source SHA-256, prior journal prefix SHA-256, prepared new import
event SHA-256, lineage's exact file SHA-256, the original recovery reason, and
previous_process_state unproven. execution_started_by_recovery is false; a
subsequent action may have started independently.

## Publication order and validation

The import reserves the destination directory and writes the exact source and
manifest, creates its journal, prepares the Imported event, then writes and
syncs the bounded lineage record using create_new before publishing the
committed event. A metadata-write failure leaves no committed Import event.
If a later publication fails, the partial reserved destination is retained and
must not be silently adopted or overwritten. This uses existing local journal
publication behavior, not an additional power-loss durability guarantee.

Old recovery eligibility is checked again while holding the original job's
writer lock. The record identifies the previous committed revision, source,
and reason (unfinished_action, recorded_failure, residual_output_observed).
The prior history digest hashes the UTF-8 domain line
SOULFORGE-FRESH-RECOVERY-HISTORY-v1 followed by a newline and each ordered
lowercase SHA-256 of the serde_json compact v1 JobEvent encoding followed by
a newline. The new import digest hashes the same compact encoding of its
prepared first event. These are logical record digests, not raw journal
whitespace hashes. The lineage file SHA-256 is over its exact stored bytes.

Status reads the bounded strict JSON record; checks both current jobs'
committed input and artifact integrity; replays the original prefix and
checks its hash; checks the new first event is the bound Imported record;
and rechecks sampled journal histories and lineage bytes. Subsequent
legitimate journal appends do not invalidate the historical binding. Missing,
malformed or altered records fail without a success report. A residual output
reason identifies historical presence only, not current existence or content.

## Limits

- The record is trusted local evidence, not a signature, authenticated run
  identity, global filesystem transaction, or a defense against a hostile
  writer who can recompute digests.
- Old recovered jobs made before this extension have no lineage record; they
  remain usable under their original contract, and lineage status rejects
  them. No migration or fabrication of missing records is performed.
- Status does not acquire a lock or reserve an action, inspect running
  processes, stop containers, or clear outputs. Sampling is non-atomic.
- Ordinary job commands are not converted into lineage enforcement gates.
  The user still needs independently established process termination and
  reviewed authorization before any further execution.
- Same-job resume, actual cancellation and formal shared release remain open.

## Verification (27 December 2026 IST)

Adding the new command reproduced a Windows Debug main-thread stack overflow
on ordinary CLI entry points, including init. The public Windows CLI now
parses and dispatches on one explicitly sized 8 MiB thread stack, while the
internal inert worker gate remains on the original thread. No new executable,
dependency, unsafe code, or process ownership mechanism was added.

Full locked offline Rust workspace: 118 ordinary tests passed in Debug and
118 in Release, no failures, five explicit opt-ins skipped per ordinary run.
All five distinct opted-in Debug worker tests then passed using the previously
reviewed official native Python 3.13.17 runtime, including the actual
60-second timeout and the descendant with no inherited capture pipes.
Formatting, all-target Clippy with warnings denied, relative Markdown links
and diff checks passed. The new lineage regressions include receipt-write
failure before import publication, later valid journal appends, old/new
event and input changes, malformed or missing receipts, residual observation,
concurrent same-destination recovery and CLI help/version.
