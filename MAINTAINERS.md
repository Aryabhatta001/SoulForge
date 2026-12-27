# SoulForge maintainers and ownership

The repository belongs to [Aryabhatta001](https://github.com/Aryabhatta001).
The maintainers below own the project responsibilities listed here.

| Maintainer | GitHub | Responsibilities | Owned paths |
| --- | --- | --- | --- |
| Akshay Sharma | [@Akshay82480sharma](https://github.com/Akshay82480sharma) | Lead maintainer, Rust core and CLI, project/IR, state/event storage, shared contracts, integration and release decisions | `crates/`, `schemas/`, `.github/`, project documentation and otherwise unassigned files |
| Rudrarajsinh Rana (Rudraraj) | [@Rudrarajsinh-Rana](https://github.com/Rudrarajsinh-Rana) | Python analysis and translation maintainer, shared contract compatibility | `intelligence/`, `verification/test_worker.py`, `verification/test_pipeline.py`; shared review of `schemas/` and job contract fixtures |
| Mahammad Rehan Khatri (Rehan) | [@Rehan-503](https://github.com/Rehan-503) | Studio maintainer and end-to-end verification coordinator | `studio/`, `verification/` except the Python tests owned by Rudraraj; shared schemas, job contract fixtures and CI workflow review |

## Review and handover

[CODEOWNERS](.github/CODEOWNERS) records GitHub review owners. Rudraraj's current
handle is `Rudrarajsinh-Rana`; it replaces the earlier `ru-2008` entry.
For shared contract changes, involve the Rust, Python and Studio consumers.
Each author runs the checks in [CONTRIBUTING.md](CONTRIBUTING.md) and provides
the changed behavior, test results and known gaps for review.

These records describe responsibilities; GitHub repository access and branch
review rules are configured separately. CODEOWNERS requires write access for
an owner to receive review requests, and listing multiple owners does not
require approval from every listed owner. Do not infer an accepted invitation
or configured branch protection from this file.

Akshay records release decisions after the required validation and review.
Akshay selected Apache License 2.0 for the project source and reported team agreement on 22 December 2026. The canonical [local LICENSE](LICENSE) does not establish third-party or fixture rights. Reconcile provenance and independent review before release; publication of a review candidate is not formal release approval.

## Current integration checkpoint (23 December 2026)

- **Akshay:** [published reviewed core checkpoint](https://github.com/Aryabhatta001/SoulForge/commit/31c7c451f1986f62eca5c981f00965fbe1015428) includes provisional inventory-v2 inspection, guarded static retry/capture/deadline and exact native fixture v2 sandbox/cleanup receipts. Local Rust Debug/Release 95/95 each, full Python/CLI/Studio and approved fixture checks passed. [Owner-approved exact greeting parity](docs/approved-greeting-parity-2026-12-23.md) records Akshay's reported fixture provenance and Apache 2.0 permission only.
- **Rudraraj:** retains Python analysis and translation ownership; confirm own fixture provenance and proposed inventory/worker protocol with the other consumers.
- **Rehan:** retains Studio and end-to-end verification ownership; confirm own fixture provenance and shared schema/CI review. Hosted [Checks run](https://github.com/Aryabhatta001/SoulForge/actions/runs/51329965769) completed successfully for core commit 31c7c45, Windows and isolated jobs; shared consumer review remains separate.

Shared acceptance of inventory/AppSpec/worker outcome contracts, general process-tree recovery/cancellation/resume, additional authorized fixtures, real resource measurements, third-party provenance and release remain open. No change to assignments or implied teammate sign-off. See [README](README.md), [TODO](TODO.md) and [roadmap](docs/roadmap.md).

The dated `handoffs/` source snapshot preserves the earlier team records.
Use this file and the root CODEOWNERS for current assignments.

## Published core follow-up (26 December 2026)

Akshay published [`a73ecb6`](https://github.com/Aryabhatta001/SoulForge/commit/a73ecb6cc9aed4bb8962bbc42f43bcd805149339), merging main `a0a4561` and preserves the existing CLI redesign. The typed status diagnostic is a core producer change; Rehan retains consumer display and independent verification ownership. Resource-evidence v2 is a proposal for joint review, not a shared contract approval. No assignments or release decisions have changed.

The [Akshay fixture reconciliation](docs/akshay-fixture-reconciliation-2026-12-26.md) verifies 18/18 exact previously owner-confirmed file hashes. This does not cover Rudraraj, third-party assets or formal release acceptance.

Hosted [Windows and isolated checks](https://github.com/Aryabhatta001/SoulForge/actions/runs/51978892362) passed for `a73ecb6`. Current security boundaries are in [SECURITY.md](SECURITY.md); no release approval.

Akshay's [fresh-source recovery](docs/fresh-recovery.md) is a separate core
command with a stdout receipt. Rehan's future consumer review remains separate;
no shared schema, cancellation/resume or release approval is implied.

Akshay's [experimental Windows static containment](docs/windows-contained-static.md)
is an opt-in native core/CLI change, not team gate acceptance. Rudra and Rehan
retain their worker protocol and Studio ownership.

Akshay owns the [static retry inspection and stop policy](docs/static-retry-plan.md).
Rehan retains Studio consumer ownership; Rudra retains worker integration.
No new shared cancellation or same-job resume contract is accepted.

Akshay owns the [fresh recovery lineage](docs/fresh-recovery-lineage.md) core
producer and read-only CLI status. Rudra and Rehan retain worker and Studio
integration ownership; no shared acceptance or release sign-off is implied.

Akshay owns the [single-job native packaging](docs/native-source-package.md)
core and CLI. Rudra and Rehan's worker and Studio integration scope is
unchanged. The package is not a verified release artifact.


Akshay owns the [native single-job fixture runner](docs/native-single-fixture.md)
and proposed post-V1.0 core milestones. Rudraraj and Rehan retain their producer,
Studio and independent verification responsibilities. No shared contract or
version gate is accepted by this narrow fixture checkpoint.

Akshay owns the local [native fixture evidence export](docs/native-evidence-export.md) core/CLI. The [v0.1 checkpoint report](v0.1.md) distinguishes scoped tests from shared milestone acceptance; teammate responsibilities are unchanged.

Akshay owns the [exact Linux binary export](docs/native-binary-export.md) and local benchmark observation. Integrated shared repair, benchmark methodology, Studio/user approval workflow and final acceptance remain shared/assigned work.

Akshay owns the exact native [two-attempt repair](docs/native-bounded-repair.md) core/CLI. Rudraraj retains general provider/worker repair and Rehan retains Studio/independent integration ownership. Formal v0.1 remains HOLD.

Akshay owns the [native handoff manifest and explicit native Verify/Export routing](docs/native-handoff.md). Rudraraj and Rehan retain general worker and Studio integration/acceptance. The local native handoff does not establish shared contract approval.

Akshay owns the exact calibrated greeting benchmark tooling and raw evidence; generalized process-tree resource metrics and independent Studio verification remain shared work.

Akshay owns [digest-approved differential verification and export](docs/differential-cli.md) for tracked supported translator drafts. Rudraraj owns general translator/repair support; Rehan owns consumer and shared verification review. The legacy journal/Studio contract is unchanged pending agreement.

Akshay owns the [contained static cancellation request](docs/static-cancel.md) and local fresh-recovery boundary; authenticated shared termination/resume contracts and Studio integration remain joint with Rudraraj and Rehan.


Akshay owns the core resource comparison, local lesson acknowledgement, retained Job Object accounting and bounded string-module assembly. Rudraraj retains analyzer/translation; Rehan retains Studio/independent verification. Shared approvals and release gates remain open.


## Pull-request-only review policy
Each contributor submits their work through a PR to main. CodeRabbit is advisory; independent human approval and the applicable CI and contract-owner reviews are required. Configuration changes are versioned through PRs when supported. Administrative settings that cannot be versioned require separately authorized application of a documented reviewed proposal.
