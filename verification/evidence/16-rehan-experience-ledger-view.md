# Studio experience-ledger view (v0.1.3)

- **Date:** 2026-12-26
- **Base commit:** `c68bc690fa4daaeffe0fe14d3697cbfdf916b8c6` (`main`), plus uncommitted changes to `studio/index.html` (SHA-256 `a784fb76…dd5e`), `verification/studio.cjs`, `verification/studio_live.cjs` and two new fixtures
- **Owner:** Rehan (`@Rehan-503`). **Reviewer:** pending
- **Disposition:** the Studio view and live checks are complete for what the core provides. **The v0.1.3 gate is not met**, because no lesson is ever reused: the core has no approved-reuse path. The gate stays **HOLD**.

## What was added

`studio/index.html` now has a read-only view of the native `list-lessons` and `record-lesson` report: experience report v1, `authority: none`. The view:

- validates every field strictly, and rejects unknown statuses, duplicate lesson IDs, extra fields, any non-`none` authority, and a verification revision later than the job revision
- shows, per lesson, the status with its reuse meaning, the kind, the strategy version, provenance (verification event revision, job revision at proposal, event ID), the proposal SHA-256 and the UTC expiry
- shows the status counts, `Reuse source  none (no approved reuse exists)`, and the line `Not available in core: approve for reuse, reject, delete, rollback.`
- has no buttons or other controls, which `verification/studio.cjs` enforces

Screenshot of the view in real headless Firefox, with real CLI output (`lessons-after-export.json`, SHA-256 `a73edc5d…e90`): `verification/evidence/screenshots/16-studio-lessons-view.png` (SHA-256 `a560f4d6…24ad`).

## PDF 0.1.3 items against real behavior

| PDF item | Result | How it was checked |
| --- | --- | --- |
| Provenance shown | done | live: verification event revision, proposal digest, event ID |
| Approval (to retain) | done (retention only) | `record-lesson` without `--approve` refused |
| Reject | **missing in core** | no command exists; Studio says so |
| Revoke | done | needs `--approve` and a matching digest (both refusals tested); the revoked record is retained and can't be recorded again |
| Delete | **missing in core** | there is no deletion, by design ("no data is silently erased"); a privacy deletion policy is open |
| Explicit reuse source | **missing in core** | there is no reuse path; Studio shows `none` |
| Rollback | **missing in core** | not provided |
| Cross-project isolation | done | the `greet` proposal is rejected by `other`. A copy relabelled `job_id: other` is also rejected, because it carries `greet`'s event digest. `other` lists 0 lessons |
| Replay | done | recording the identical proposal again is idempotent (still 1 lesson) |
| Redaction | done (by schema) | a proposal with an extra free-text field (`note`) is rejected; no free-form fields are accepted |
| Stale rejection | done | after `export` the proposal shows as `stale (… not reusable)` |
| Expired | Studio only | the real store can't create an already-expired lesson; covered by the synthetic fixture |

## Commands

| Command | Result |
| --- | --- |
| `node verification/studio.cjs` | pass (new checks: all four statuses, malformed status, `authority: core`, duplicate ID, extra field, empty ledger) |
| Mutation in temp copies: stale shown as reusable; authority check removed; duplicate-ID check removed; reuse source changed | all 4 detected |
| `SOULFORGE_CONTAINER_TEST=1 node verification/studio_live.cjs` | 38 passed (8 new lesson checks) |
| `node verification/studio_live.cjs` | 28 passed; lesson checks need a committed verification, so they run only with Docker |

Environment: Arch Linux x86_64, Node 22.23.2, Python 3.13.17, Docker 29.10.2, Firefox headless for the screenshot.

## Needed to close 0.1.3 (handoff)

- **Akshay, Rudraraj and Rehan:** agree the reuse semantics. That covers which approved lesson may be used by which action, recording the reuse source, rollback, the privacy deletion policy, and a reject action. The core (Akshay) would then implement approved reuse with recorded evidence, and Studio would show it.
- **Gate:** "approved project-scoped lesson reused with evidence" can't be shown until reuse exists. Isolation, the other half of the gate, passes in the live checks above.
