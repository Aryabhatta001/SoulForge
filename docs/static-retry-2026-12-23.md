# Provisional static-worker retry gate (Akshay scope; local draft)

Base combined main `652b49cc7c22a8d8064c26ea1c60188a57f92b1a`; earlier local CI and inventory-v2 checkpoint retained. No release/teammate agreement implied.

## Scope

Normal Rust CLI `analyze` / `draft` allow the first recorded start for that static action. A subsequent start through the legacy worker CLI requires explicit review of an eligible failure using `retry-static`:

```text
soulforge status demo --json --workspace workspace
soulforge recovery-plan demo --workspace workspace
soulforge retry-static demo --action analyze --approve --revision N --source-sha256 EXACT_HEX --workspace workspace
```

Use the exact freshly reviewed revision and raw imported source digest from status. An operator must deliberately re-evaluate each failed attempt; no automatic repair, retries, cancel or resume. The distinct command only opens an already tracked job (no adoption), only supports Analyze/Draft, and is limited to three lifetime committed starts per job/action (initial + two reviewed retry starts). Budget is a fixed local policy backed by journal history; changing job ID or using a different tool is not a license to bypass review. This is not an authenticated policy for arbitrary tools, native assembly, Verify/Export or prior legacy adopted history; `attempt-plan` still reports caller-supplied inspection budget and does not independently grant authority.

## Fail-closed transition table

| Current observation | Last committed state/files | Allowed next behavior |
| --- | --- | --- |
| Never started this static action | Existing valid imported/analyzed state and journal | Normal CLI start, subject to existing state/artifact/lock checks |
| Latest action failed before a child was created (explicit missing worker, new spawn failure NotFound/PermissionDenied) | State unchanged, committed files preserved | Only exact review-bound `retry-static`, with remaining budget and clear destination |
| Child was created but wait/read failed | Terminal state unknown; unfinished journal start retained, possible residual output | No static retry; inspect/preserve, never infer termination |
| Child exited unsuccessfully / old combined launch classification / output rejected / unknown diagnostic | State unchanged; possible retained artifacts | No static retry; inspect/preserve, fresh reviewed work only under independent safeguards |
| Unfinished start / stale review / changed source / observed writer lock / residual destination / exhausted budget | Commit state/journal/outputs retained | Refuse before recording new start; never clear lock, remove outputs or advance |
| Reviewed retry completed successfully | Existing completion checks validate and commit exact artifacts | Normal state transition; stale review cannot replay |

The launcher now separates an actual `spawn()` error from a subsequent `wait_with_output()` failure. Spawn failures are recorded as safe diagnostics distinct from wait errors; raw worker stderr is still withheld. A wait error leaves the journal start unfinished, not a terminal failure. The CLI releases only its own writer lock on return; all subsequent action starts remain blocked by the unfinished journal. Only exact allowed pre-child diagnostics from the trusted local journal qualify. A supplied worker report or nominal acknowledgement never qualifies. The journal is still trusted local evidence, not proof against hostile writers/authentication. No process-tree termination is claimed or executed, no arbitrary process is inspected/killed, and this does not provide timeout/cancel/resume, residual reconciliation or a general worker retry authorization protocol. Existing verify/export approval and native-assembly safeguards remain unchanged; their lifecycle is out of scope.

## Local verification (final snapshot)

- Locked offline workspace Debug 87/87 and Release 87/87 passed (one separately opted-in Python test ignored by default in each profile). Formatting, all-target Clippy with warnings denied, debug build and diff check passed. Five new ordinary tests cover the actual nonexistent executable spawn classification, ambiguous wait preserving unfinished start, fixed budget with two reviewed starts, identity/revision/approval/lock/residual blockers, rejection of normal worker exit and old launch diagnostics.
- Explicit `cargo test --workspace --locked --offline --test static_retry -- --ignored` passed 1/1 with actual Python 3.13.14 static greeting analysis and draft. Prior no-child journal events in this fixture were synthetic, not an observed failure of Python. Reviewed analyze rev3 progressed to analyzed rev5; reviewed draft rev7 progressed to drafted rev9, with exact source digest and expected greeting contract, old review rejected. No original or generated app was executed by this retry fixture.
- Existing Python 3.13.14 standalone runner 21/21 (all existing cached Docker opt-in greeting checks enabled), Python CLI 10/10 and Studio passed. No hosted CI run, commit, publication, process termination claim or release.
