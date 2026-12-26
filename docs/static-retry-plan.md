# Static retry inspection and stop policy

Development checkpoint after v0.1.0-alpha.1. The existing recovery-plan and
retry-static output and journal formats stay unchanged.

## Inspection

    soulforge retry-static-plan JOB --action analyze --workspace workspace

Only Analyze and Draft are supported. JSON envelope version 1 has kind
static_retry_plan and authority none. It reports job ID, committed revision,
source SHA-256, committed state, requested action, committed start count,
maximum starts (3) and remaining budget (not an authorization). No source
contents, paths, raw worker diagnostics or process IDs are returned.

| Disposition | Meaning / next step |
| --- | --- |
| lock_observed | A writer lock was visible at a sampling point; preserve it and investigate. |
| journal_changed | Concurrent committed changes were observed; inspect again. |
| unfinished_action | No accepted terminal event; preserve all state. No retry/resume. |
| not_eligible_failure | Latest event is not an exact supported pre-child failure for this action. |
| attempt_budget_exhausted | Initial start and both reviewed retries consumed. |
| output_already_exists | Existing destination blocks a new start; preserve it. |
| start_precondition_blocked | Other shared start preconditions failed; investigate, do not retry. |
| eligible_for_review | Observed exact supported failure and unexhausted budget. Review identity and prerequisites before explicit retry. |

Inspection does not acquire a lock or reserve an attempt. It checks current
committed integrity, exact current events, start preconditions and lock
presence; no atomic snapshot or process observation is claimed. Another
writer can change state immediately afterward. Actual retry requires
explicit approval, exact current revision and source hash, and repeats the
checks under the writer lock. No interpreter capability is inferred.

## Stop transitions (current implementation, not a future contract)

| Observation | Last committed state | Retained files | Next allowed action |
| --- | --- | --- | --- |
| Supported spawn failure before child creation | Previous completed state + Failed | Source and committed outputs; no automatic removal | Reviewed retry only when all checks pass |
| Worker exited but output rejected | Previous completed state + Failed | All residual output | Inspect or approved fresh-source recovery; no static retry |
| Wait failure or 60s deadline with child status uncertain | Previous completed state + Started | Source, journal and residual files | Inspect; no in-place retry/resume |
| Anonymous Windows job closed | Previous completed state + Started on timeout | Source, journal and residual files | No terminal proof; inspect or approved fresh-source recovery if unlocked |
| Observed lock | No change | Lock and every file | Investigate without lock removal |
| Verified complete action | Existing completed state | Committed artifacts | Normal next action after existing gates |

A genuine cancel/resume feature still needs a reviewed unique run identity,
an authenticated owner-scoped request, a supervisor-only termination
operation on the exact owned group, retained-handle zero-active accounting,
bounded drain/cleanup, and durable receipts tied to the current committed
revision and validated residual artifact disposition. Kill-on-close alone
cannot verify the group after handle closure. Unknown state stays unfinished;
no PID/name-based killing, lock deletion, output adoption, or inferred success.

No new dependency or unsafe code is introduced by this inspection. The Windows
containment candidate and default worker execution are unchanged. Shared
worker and Studio integration and formal release acceptance remain open.

## Verification (27 December 2026 IST)

Offline locked Rust workspace: Debug 112 passed and Release 112 passed,
zero failures and five explicit opt-ins skipped in each ordinary run. The
real contained native Python 3.13.17 greeting Analyze/Draft retry test was
then run separately in both profiles and passed; it checks the new
Draft plan against the exact synthetic previous failure and actual worker.
Formatting, all-target Clippy with warnings denied and relative Markdown
link checks passed. The remaining four opt-in worker tests were not rerun
for this change. Formal cancellation and release acceptance remain open.

For future termination work, Microsoft's
[TerminateJobObject](https://learn.microsoft.com/en-us/windows/win32/api/jobapi2/nf-jobapi2-terminatejobobject)
and [job accounting](https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_accounting_information)
document distinct termination and accounting operations. The reviewed
current wrapper lacks a safe explicit terminate method. A possible wrapper
must preserve the inert pre-assignment gate as well as allow bounded
termination and accounting on the retained handle; the suspended-child
adoption API alone is insufficient for the supervisor-crash case. No
additional dependency has been adopted.
