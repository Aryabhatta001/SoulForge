# Rehan v1.0 roadmap status (all milestones)

- **Date:** 2026-12-26
- **Commit:** `debc9c7dcfb2991642beea42ecd00964024967b2` (`main`)
- **Source plan:** `SoulForge_Rehan_Remaining_Work_to_V1.0.pdf` (24 Dec 2026, pinned main `0b722aa`)
- **Author:** Rehan (`@Rehan-503`). **Reviewer:** pending
- **Overall:** **HOLD.** The current formal milestone is still v0.1. No milestone gate is met, and nothing here is a release recommendation. The release decision belongs to Akshay.

## Status key

| Status | Meaning |
| --- | --- |
| PASS | gate met, with reviewed evidence |
| PARTIAL | some gate parts have evidence; others are open |
| BLOCKED | the next step needs another owner's decision, code or permission |
| MISSING | no implementation, or no verifiable artifact |

The PDF's own rule applies here: implemented modules and passing tests are not milestone approval.

## Milestones

| Milestone | Status | What is evidenced | What is open, and who it waits on |
| --- | --- | --- | --- |
| 0.0.1 Foundation | PARTIAL | The 32 shared manifest cases run in Rust, Python and Studio (`studio.cjs`); clean-tree reproduction of `0b722aa` (evidence 14) | Licences for fixtures other than Rehan's (Akshay, Rudraraj); hosted CI not checked by Rehan (no authenticated `gh`) |
| 0.1 Python CLI vertical slice | PARTIAL / BLOCKED | Real-browser v2 rejection (08 §4); real CLI to Studio through import, analyze, draft, Docker verify and approved export, with approval gates (13); independent reproduction (14); matched raw samples (15); bounded static retry (13) | 11-field v2 table and canonical wrapper (Rehan, Akshay, Rudraraj); greeting licence (Akshay); v1 resource evidence can't represent the about 1 ms candidate (Akshay, 15); v2 Studio view waits for contract approval |
| 0.1.1 Repair and recovery | PARTIAL / BLOCKED | Killed analyze: lock kept, state kept, re-run refused, reported outcome kept separate from committed state; budget exhaustion stops safely; source bytes unchanged (13) | Runtime cancel and resume, a repair diff, and timeout recovery don't exist in the core (Akshay); repair proposals are Python-side only (Rudraraj) |
| 0.1.2 Memory profiling | PARTIAL | `resource_sampler.py` (helper inclusion, warm/cold, alternating order, refuses runs whose output is wrong); 40 raw runs preserved; Studio resource view shows units, run IDs and process counts with real `resource-report` output (15) | v1 timing and CPU resolution too coarse for short runs (Akshay); a longer licensed workload; no Windows sampler |
| 0.1.3 Experience memory | PARTIAL / BLOCKED | Studio ledger view; live checks for retention approval, revoke, replay, rejection of free-text fields, cross-project isolation and stale-after-export (16) | No approved reuse, reuse source, reject, delete or rollback in the core (all three owners to agree, then Akshay) |
| 0.2 Multi-file Python | PARTIAL / BLOCKED | Studio graph and adapter views; independent oracle agrees on 5 fixtures; bundle greeting matches between original and Rust (3 of 3 runs); original behavior recorded for all 5 (17) | No Rust for the 5 fixtures (Akshay); no JSON/CSV or filesystem fixtures, and a local-import misclassification (Rudraraj); fixture licence (Rudraraj) |
| 0.2.1 Memory optimization pilot | MISSING | — | Needs a real optimization candidate and v1 resolution (15) |
| 0.2.2 Dependency optimization | MISSING (Studio) | Core `graph-plan` separates allowlist matches from unmatched dependencies, shown in Studio (17); Python mapper (Rudraraj) | No substitution or install path exists to test; no licensed substitute |
| 0.3 JavaScript / Node | MISSING | 3 Node fixtures and a static analyzer exist (Rudraraj); adapter registry: `node_js` `unsupported` (17) | No Node adapter in the core, so the async, error and CLI replay can't be run against a reconstruction |
| 0.3.1 Compatibility engine | MISSING (Studio) | `compare-observations` core command and Python comparator exist | Golden-file set and the settings-migration scope aren't defined |
| 0.4 Electron / desktop | BLOCKED | 2 desktop fixtures and an analyzer exist (Rudraraj); registry: `desktop_ui` `unsupported` | Needs a Windows host and a desktop adapter |
| 0.4.1 UI intelligence | MISSING | Python UI inventory only | Depends on 0.4 |
| 0.4.2 UI verification | MISSING | Python comparator only | Depends on 0.4 |
| 0.5 Runtime intelligence | MISSING | Python correlator only; registry: `runtime_observation` `unsupported` | Consent and redaction contract; authorized sandbox capture |
| 0.5.1 Background service | MISSING | Static audit only (`measured_savings: None`) | No service exists to measure |
| 0.5.2 Advanced resource optimization | MISSING | — | Depends on 0.1.2 resolution and a real candidate |
| 0.6 Authorized binary research | MISSING | Header-only metadata inspector that requires authorization and `license_ref` (Rudraraj) | Needs a project-owned compiled fixture and an authorization scope decision |
| 0.6.1 Hybrid reconstruction | MISSING | Python conflict resolver only | Depends on 0.6 |
| 0.7 Java and C# | MISSING | 1 fixture each and static analyzers; registry: `java_csharp` `unsupported` | No adapter; no serialization or exception cases |
| 0.8 C/C++ | MISSING | 1 fixture and a boundary scanner; registry: `c_cpp` `unsupported` | No FFI adapter; no ABI test |
| 0.8.1 Hardware | MISSING | Read-only spec validator (Rudraraj); registry: `hardware` `unsupported` | No adapter or simulator |
| 0.9 Production hardening | MISSING | Several fail-closed findings recorded (13, 15, 17) | Full regression on Windows, dependency/licence/security review, recovery drills |
| 0.9.1 Self-improving intelligence | MISSING (Studio) | Core `record-experiment` / `list-experiments` / `withdraw-experiment`; Python evaluator | No held-out data set or strategy to evaluate |
| 0.9.2 Release candidate | MISSING | — | Frozen commit, clean machine, install/uninstall/rollback |
| 1.0 Stable Windows platform | BLOCKED | — | All of the above; Windows; Akshay's Go/Hold decision |

## Reproducible checks at `debc9c7` (Linux; Python 3.13.17; Docker 29.10.2)

| Command | Result |
| --- | --- |
| `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings` | pass |
| `cargo test --workspace --locked` | 97 passed, 4 ignored; ignored run 4/4 |
| `python3 -I verification/run_python_checks.py` | 28/28 |
| `test_pipeline.py` / `test_cli.py` with `SOULFORGE_CONTAINER_TEST=1` | 13/13, 10/10 |
| `node verification/studio.cjs` | pass |
| `node verification/studio_live.cjs` / with Docker | 33 / 43 passed |

Not run: Windows (any check), hosted CI inspection, clean-machine install.

## Decisions waiting on others

| Owner | Decision or work | Unblocks |
| --- | --- | --- |
| Akshay | Canonical v2 wrapper and v2 approval (with Rudraraj and Rehan) | 0.1 Studio v2 view |
| Akshay | Finer resource evidence units, or a longer licensed workload | 0.1 benchmark, 0.1.2, 0.2.1, 0.5.2 |
| Akshay | Runtime cancel/resume contract, repair-diff authority, timeout recovery | 0.1.1 |
| Akshay | Typed JSON diagnostic when `status --json` fails closed | Studio error UX (0.1, 0.9) |
| Akshay | Multi-file Rust path beyond the exact greeting; optionally edges in `graph-plan`; source-text command | 0.2 |
| Akshay, Rudraraj, Rehan | Lesson reuse semantics, reject, delete, rollback | 0.1.3 |
| Rudraraj | Fixture licence confirmations; JSON/CSV and filesystem fixtures; local-import classification fix | 0.1, 0.2 |
| Akshay | Licence confirmation for `greeting.py`, the job manifests and the bundle fixtures | 0.1 |
| Rehan | Licence and permission scope for the 22 Studio fixture files | 0.0.1, 0.1 |
| Rehan | Windows run of `studio_live.cjs` and the full suite | 0.4, 1.0 |

## Recommendation to Akshay

**HOLD.** The v0.1 gate needs a licensed CLI fixture that passes behavior, bounded repair, a matched benchmark and a human-approved export. Behavior, the approval gate, export and the static retry bound are evidenced. The fixture licence and the matched benchmark in v1 form are not. Later milestones are MISSING or BLOCKED, mostly because the core has no adapter for them.
