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

The dated `handoffs/` source snapshot preserves the earlier team records.
Use this file and the root CODEOWNERS for current assignments.
