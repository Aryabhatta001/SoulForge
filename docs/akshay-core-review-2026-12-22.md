# Akshay core review packet — 22 December 2026

Local author/test evidence and proposed decisions. **HOLD, not a formal
release decision or approval by any teammate.** This packet records the original author checkpoint and was initially
local, before isolated integration of the latest main. At that checkpoint no merge, push, release, remote license publication or team communication occurred.

## Reviewed snapshots and ownership

- Local checkout base: `85fe3f93c38e7d84b50739c1c0f9ed0c2c12a410` plus
  Akshay-owned working changes; not a clean reproducible release candidate.
- Published GitHub main was separately read by the review coordinator at
  `adc246c1748a1c7e4bfe1f6b60850a2ee135dcdb` (Rehan, 22 December).
  This checkout has not fetched, merged, or overwritten that work. Viewer,
  inventory and release-evidence changes on main need explicit reconciliation
  and a common reviewed candidate before their tests count for this checkout.
- Proposed team per revised three-person guide: Akshay Rust/core and shared
  contracts, Rudra analysis/producer, Rehan Studio/verification. Both consumers
  must agree to a shared contract change. No acceptance or attendance assumed.

## Inventory v2 consumer review — draft field decisions

Basis: remote `intelligence/proposals/inventory-v2.md` at the above main
commit, as reviewed by the coordinator. The local strict v1 analysis reader
remains unchanged. Accept means **proposal for a future distinct v2 reader**
subject to actual producer/Studio compatibility fixtures and non-author review;
it is not current v2 acceptance or silent v1 adaptation.

| v2 field | Decision | Required Rust/Studio semantics |
| --- | --- | --- |
| version | Accept | Explicit string "2". Keep v1 and v2 distinct; reject accidental fallback or mixed schema. |
| job_id | Accept | Exact valid job identity, not a path. Match independently imported job. |
| sha256 | Accept | SHA-256 of exact raw source bytes; match committed snapshot. |
| analyzer_python_version | Accept as metadata | Record actual producer runtime; not proof of interpreter compatibility, behavior or job authorization. |
| symbols (id, kind, name, qualified_name, parent_id, line) | Accept conditionally | Stable unique IDs, known kind, positive in-range source lines, parent IDs point to known symbols; preserve qualification and source order. Do not infer runtime scope/dispatch from AST. |
| entry_points (kind, api, line) | Accept as observations | Preserve documented main-guard/argparse parser/parse-args evidence, not executable commands or a complete entrypoint claim. |
| cli_arguments (flags, type, default, required, help, line) | Accept as observations | Constant-only producer values, explicit null/unknown; distinguish unknown from absent/default false. Do not generate CLI flags or defaults blindly. |
| imports (module, names, classification, line) | Accept as observations; defer resolution | Advisory classification stdlib/relative/third_party/unresolved with interpreter context. Do not install, import or resolve libraries. Multi-file graph and third-party compatibility outside v0.1. |
| dynamic_imports (api, target, line) | Accept as observations; defer resolution | Target literal or null. Unknown targets remain unresolved and require review; never execute them to discover dependencies. |
| side_effects (category, api, line) | Accept as limitations | Categories file/process/network/environment/eval_exec, with cited line and API. Treat as a warning, not permission or proof of actual side effects. Reject automatic authorization or reproduction. |
| unknowns (line, reason) | Accept | Preserve and present explicit unknowns; do not silently treat as supported behavior or suppress release blockers. |

Reject runtime behavior guesses, hidden execution, secret/network collection,
unauthorized dependencies, a claim that source order is execution order, or
v2 output being read as v1. The proposal describes static single-file analysis
only. Later alias resolution in producer implementation is reported by remote
review; verify actual implementation behavior and shared positive fixture
rather than assuming the proposal and implementation match. Need Rust and
Studio consumer validation and proof that inventory/provider tests really ran;
listed CI checks alone are insufficient for separately uninvoked test modules.

### Windows Python 3.13 requirement

Preserve explicit `py -3.13 -I -X utf8 SCRIPT ...` for the Windows worker;
do not silently fall back to another Python version. Non-Windows existing
behavior remains `python3 -I -X utf8 SCRIPT ...`. The Rust command-construction
regression inspects program/arguments only and does not launch Python. Previous
known greeting run used verified Python 3.13.14 and cached Linux images.
That is local historical evidence, not proof of current remote worker
compatibility or that every contributor has the launcher installed.
Required next: Rudra and Rehan reproduce the approved shared fixture with
Python 3.13 and reconcile remote-vs-local lifecycle compatibility.

## Job-stop decision table (current behavior and future protocol)

Last committed state means the state before the unfinished or failed action.
The existing `recovery-plan` reports observations; `attempt-plan` counts
committed starts and exhaustion under a caller-supplied **inspection** budget.
Neither command starts anything, clears locks, deletes or promotes output, or
records approval. New report identity/checks do not authenticate the live worker.

| Action/stop | Last committed state and retained committed files | Current safe next action |
| --- | --- | --- |
| Analyze fails/stops after start | Imported; immutable `source.py`, job manifest, existing journal. Analysis directory may be partial/uncommitted. | Inspect journal/lock and output observation; do not read or promote partial contents. If unresolved, retain evidence and use fresh reviewed job rather than force unlock. |
| Draft fails/stops after start | Analyzed; source/job, committed analysis and inventory IR, journal. Draft directory may be partial. | Inspect and preserve; no overwriting draft output. Reviewed repair proposal and fresh approved run only after negotiated safeguards. |
| Verify fails/stops after start | Drafted, Verified or Exported as permitted; existing source/analysis/draft contract, Rust, Cargo and previously committed verification/archive if any. Do not infer a new verdict. | Review failure and exact candidate. Prior verification is not current success. Explicit human approval required for any later verify. |
| Export fails/stops after start | Drafted or Verified; existing committed source, analysis, draft and any prior verification. ZIP may be partial/uncommitted. | Never export or disclose partial ZIP. Preserve artifacts and review failure. Any later export needs explicit review approval. |
| Failed output report with no observed process terminal proof | Any unchanged last committed state; raw output remains withheld. | Report safe diagnostic and observations only. A worker report cannot clear lock, retry or advance. |
| Cancellation acknowledgement | Any unchanged last committed state and existing files/lock. | Match independently issued request and run, then require actual owned process/child termination and artifact reconciliation. No current cancellation event. |
| Interrupted journal publication or unknown writer | Last committed replay only; retain lock and all output. | Inspect recovery, refuse state promotion and preserve evidence. No auto-resume/force-unlock. |
| Requested attempt budget exhausted | Last committed state with every committed start, including unfinished, counted for that action. | Report exhaustion; do not schedule retries. Caller-supplied budget is not persisted/enforced. Need agreed durable budget and owner/run policy before enforcement. |

Existing bounded diagnostic labels: worker location failure (error kind),
missing worker, launch failure (error kind), exit failure (exit status and
stdout/stderr byte counts, fixed known unsupported-input hint), output rejected
(error kind and byte counts). Failure recording may itself fail; preserve
unfinished state and do not expose raw streams. Future typed v1 report provides
job/run/action identity, status, safe diagnostic code and optional positive
line, residual-output and advisory retryability; cancellation has request ID.
These are not termination proof or retry permission. Budget, request lifecycle,
atomic transition, idempotent completion, and owned process tree observation
remain integration-dependent. No state mutation is added by the stop table.

## Exact outstanding Akshay rows (local author disposition)

| Remote TODO row | Local author progress | Still required |
| --- | --- | --- |
| Address consumer feedback | Proposed inventory-v2 field decisions above; shared v1 worker sample and read-only inspect. | Reconcile remote main with local changes and obtain Rudra/Rehan compatibility responses. |
| Diagnostics, cancellation, bounded recovery | Typed diagnostics, durable journal/recovery, v1 outcome validation, read-only attempt-budget exhaustion and stop table. | Negotiated process/worker authority and end-to-end safe cancellation, bounded retry/resume; do not mark production feature complete. |
| Repository license and release decision | Apache 2.0 selected by Akshay; he reports team agreement on 22 December. Canonical local LICENSE added; HOLD recommendation below. | Verify contributor rights and third-party/fixture provenance; reported agreement is not independent release sign-off. |
| Inventory field decision & Windows Python 3.13 | Field proposal above; command-construction regression preserves explicit launcher. | Shared v2 fixtures/actual consumer implementation and non-author agreement. |
| Job-stop transition table | Table above, offline CLI fixtures for attempt counting and no mutation. | Worker/Studio agreement and real termination/recovery acceptance. |
| Review Rehan evidence, Rudra permissions, release go/hold | HOLD recommended; remote evidence distinct from local; scope and review gaps below. | Verify exact reconciled reviewed commit, complete independent tests, signed-off fixture permissions and release owner decision. |

## Proposed repository license

Akshay selected **Apache License 2.0**, then reported the teammates agreed on 22 December 2026. The canonical local LICENSE was fetched from the official Apache text URL, 11,358 bytes, SHA-256 CFC7749B96F63BD31C3C42B5C471BF756814053E847C10F3EB003417BC523D30.
See the [official license text](https://www.apache.org/licenses/LICENSE-2.0)
and [GitHub licensing guide](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository).
Verify every contributor's rights and assent, third-party dependencies and fixture
licenses/provenance before publishing the local license on a reviewed commit. This records the project-source license selection only; it does not claim rights in third-party fixtures or dependencies.
Proposal selection is not authorization to relicense others' work, merge,
publish, or claim release acceptance. No remote license change, publication or teammate communication.

## Reconstruction P0 handoff

The local [proposed AppSpec v1](app-spec-plan.md) and `spec-plan` CLI bind a
shared logical module proposal to committed analysis, source and spec hashes.
The planner exposes module assignments and counts, not actual generated code,
dependency lock or human approval. Rudra/Rehan can independently review the
sample. Real approval binding, patch validation, Cargo assembly and dependency
lock remain external integration gates, not silently inferred from a draft.

## Non-author release evidence and fixture-permission review

The coordinator's read-only GitHub audit of the pinned main commit found:
- Rehan's six attributed checklist rows marked complete, including Studio,
  CLI cross-check, and independent greeting evidence. The
  [release evidence report](https://github.com/Aryabhatta001/SoulForge/blob/adc246c1748a1c7e4bfe1f6b60850a2ee135dcdb/verification/evidence/03-release-evidence.md)
  records remaining licensing, fixture provenance and branch-protection gaps.
- Rudra's 13 of 16 attributable checklist rows complete. Native CLI lifecycle
  rerun, inventory compatibility review, and repair evidence/stopping rules
  remain. Fixture/source permissions still require explicit documented
  provenance; project license selection does not settle them.
- All 19 observed GitHub Actions runs succeeded, including
  [the latest Windows/Linux run](https://github.com/Aryabhatta001/SoulForge/actions/runs/50990869809).
  Inventory and provider tests are not separately invoked by CI, so do not
  infer their passing. No releases, tags or pull requests were observed.
- These are remote evidence observations, not fresh local reproduction or
  teammate approval of local changes. Reviewers must reproduce a common
  reconciled candidate before formal go.

## Current go/hold recommendation

**HOLD** for GitHub `adc246c1748a1c7e4bfe1f6b60850a2ee135dcdb` and the
distinct local working tree. Previous verified native greeting and benchmark
evidence and the read-only Rust contract tests are useful, not a release.
Remote main has later teammate changes; there is no shared reviewed revision
with a validated end-to-end compatibility outcome, demonstrated bounded
repair/resume/cancellation, fixture licensing and approved repository license,
and independent agreed benchmark evidence. Do not publish a release or mark
V0.1 accepted. Akshay's final decision remains his; use this packet in
non-author review with Rudra and Rehan. Apache 2.0 was selected by Akshay with user-reported team agreement. The canonical local LICENSE is present; third-party and fixture provenance are still pending. No release was published at the author checkpoint; subsequent maintainer-authorized main integration is not release acceptance.
