# SoulForge development roadmap

## Team assignments

These three members own the work listed under their names in each milestone. Akshay tests the Rust core and CLI, Rudraraj tests the Python pipeline, and Rehan checks the complete workflow across components.

| Developer | Roadmap work | Next deliverable |
| --- | --- | --- |
| Akshay (@Akshay82480sharma) | Core, CLI, shared schemas and release decisions | Reconcile typed worker/AppSpec contracts with both consumers; prove process lifecycle and lock-aware fixture verification. See [daily TODO](../TODO.md) and [core milestone matrix](akshay-v1-core-matrix-2026-12-22.md). |
| Rudraraj (@Rudrarajsinh-Rana) | Analysis, Python worker, translation and their regression tests | Complete the Python 3.13 native lifecycle rerun, inventory-v2 permitted-fixture compatibility, and bounded repair evidence/stopping rule. |
| Rehan (@Rehan-503) | Studio and Verification, including end-to-end fixtures and CI | Review new shared contracts and integrated core candidate; the greeting viewer, CLI cross-check and independent evidence are recorded complete at the pinned main checkpoint. |

## Current status

The foundation and Python CLI are in progress. Static analysis, constrained
string translation and draft review are available. The greeting fixture has
passed live Docker comparison and ZIP export locally. Day 2 adds typed Rust
job/behavior validation and a draft behavior schema; consumer review is pending.
Desktop packaging, repair, profiling and later milestones remain open. See
the [local workflow](../README.md) and [Day 2 handover](day-2.md).

Days 3-7 add native import, source/artifact integrity checks, inventory IR,
persisted job events, status inspection and legacy tracking. These are draft
core interfaces for consumer review, not a completed milestone. See the
[Days 3-7 handover](days-3-7.md) for scope and storage limitations.

The published core checkpoint [31c7c45](https://github.com/Aryabhatta001/SoulForge/commit/31c7c451f1986f62eca5c981f00965fbe1015428) adds separate [provisional inventory-v2 inspection](inventory-v2-inspection.md), [guarded static retry](static-retry-2026-12-23.md), [bounded capture](worker-capture-2026-12-23.md), [static deadline](static-deadline-2026-12-23.md), and [native fixture v2 sandbox/cleanup receipts](native-fixture-runner.md). The [exact owner-approved two-file Python/native greeting output/exit parity](approved-greeting-parity-2026-12-23.md) is complete locally. Joint contract acceptance, generalized cancellation/resume, legacy native Verify/Export integration, matched resource measurements, additional independent fixtures, team provenance and V1.0 remain open. Local 95/95 ordinary Rust tests each profile and full Python/CLI/Studio checks passed; hosted Windows and isolated checks also passed for that exact commit ([run 51329965769](https://github.com/Aryabhatta001/SoulForge/actions/runs/51329965769)). No formal milestone or release approval is implied.

Before advancing, record the test results, fixture permissions, known gaps
and release decision. Keep expected results separate from generated code.
Use isolated builds and execution for imported and generated programs.
Compare equivalent workloads on the same machine and retain raw measurements.
Only reuse approved lessons with supporting evidence and a rollback path.

## 0.0.1 Foundation

- **Akshay (Core and CLI)** Cargo workspace, job manifest, schema versions, permissions and CLI scaffold.
- **Rudraraj (Analysis)** Python worker scaffold, provider contract, sample analysis JSON.
- **Rehan (Studio and Verification)** Tauri/React shell, import screen, mock contract consumer.
  - Verify delivery. CI, licensed fixtures, schema validation, branch rules and isolation design.

**Acceptance** Validate the same manifest in every consumer. Build from a clean checkout and verify branch checks.

## 0.1 Python CLI vertical slice

- **Akshay (Core and CLI)** Typed behavior contract, job state, Rust generation/assembly, Cargo diagnostics, isolated runner integration and export.
- **Rudraraj (Analysis)** AST inventory, evidence-linked requirements, Rust proposal and bounded compile repair.
- **Rehan (Studio and Verification)** Import, spec approval, build progress, review and export screens.
  - Verify delivery. Run original and Rust in isolation. Differential tests, baseline RAM/startup, security checks.

**Acceptance** One licensed CLI fixture passes mandatory behavioral tests, bounded repair, benchmark and human export approval.

## 0.1.1 Repair and recovery

- **Akshay (Core and CLI)** Retry budgets, cancellation, resumable jobs, typed diagnostics and immutable inputs.
- **Rudraraj (Analysis)** Classify diagnostics, propose minimal patches, stop on repeated failures.
- **Rehan (Studio and Verification)** Repair diff, attempt counter, cancel/resume and error messages.
  - Verify delivery. Inject compiler/provider failures, timeouts and interruptions. Verify no source mutation.

**Acceptance** Failure tests pass. Exhausted budget stops safely. Successful resume preserves artifacts.

## 0.1.2 Memory profiling

- **Akshay (Core and CLI)** Process-tree lifecycle hooks, artifact metrics and run identifiers.
- **Rudraraj (Analysis)** Explain candidate memory hotspots with evidence. Distinguish measured data from hypotheses.
- **Rehan (Studio and Verification)** Show private bytes, working set, peak and startup metrics with units and run context.
  - Verify delivery. Implement warm/cold trials, process-tree sampling, median and variability. Include helper processes.

**Acceptance** Repeatable baseline and Rust measurements on same machine/workload. Raw samples exported.

## 0.1.3 Experience memory

- **Akshay (Core and CLI)** Versioned experience store, project scoping, retention and redaction hooks.
- **Rudraraj (Analysis)** Extract candidate lessons from verified fixes. Retrieve only approved applicable records.
- **Rehan (Studio and Verification)** Show provenance, review, reject and delete controls.
  - Verify delivery. Test isolation, secret redaction, replay and stale lesson rejection.

**Acceptance** Project-local approved lesson can be reused with evidence. No cross-project leakage.

## 0.2 Multi-file Python

- **Akshay (Core and CLI)** Module graph integration, config/filesystem adapters, project assembly and dependency mapping.
- **Rudraraj (Analysis)** Imports, packages, symbols, feature extraction and unsupported behavior flags.
- **Rehan (Studio and Verification)** Dependency graph, multi-file browser and unknown-feature review.
  - Verify delivery. Five licensed fixtures across three categories. JSON/CSV, filesystem and error tests.

**Acceptance** All required cases in declared fixture scope pass. Unsupported dependencies explicitly reported.

## 0.2.1 Memory optimization pilot

- **Akshay (Core and CLI)** Bounded caches, lazy allocation, buffer reuse or streaming where justified.
- **Rudraraj (Analysis)** Generate optimization proposals tied to profile and behavior constraints.
- **Rehan (Studio and Verification)** Before/after memory chart, optimization diff and approval.
  - Verify delivery. Profile allocation/lifetime behavior and run functional regression plus memory trials.

**Acceptance** At least one measured memory improvement beyond noise without violating behavior or other agreed budgets.

## 0.2.2 Dependency optimization

- **Akshay (Core and CLI)** Dependency resolver, locked versions, allowlist and substitution adapters.
- **Rudraraj (Analysis)** Map library capabilities, alternatives and gaps. Avoid invented equivalence.
- **Rehan (Studio and Verification)** Dependency comparison, license flags and replacement approvals.
  - Verify delivery. Test replacement behavior, installation footprint, vulnerabilities and license policy.

**Acceptance** Approved substitution passes compatibility and measured footprint comparison. No prohibited dependency.

## 0.3 JavaScript / Node

- **Akshay (Core and CLI)** Adapter interface, async runtime mapping and Rust project integration.
- **Rudraraj (Analysis)** Analyze JS imports, promises, events and errors. Produce evidence-linked specs.
- **Rehan (Studio and Verification)** Language selection, async/dependency views and limitations.
  - Verify delivery. Three Node fixtures with async ordering, failures and CLI/backend behavior.

**Acceptance** Declared Node fixtures pass. Unsupported npm/native addons flagged.

## 0.3.1 Compatibility engine

- **Akshay (Core and CLI)** File format, CLI flags, exit codes and API/protocol adapters.
- **Rudraraj (Analysis)** Extract observable contracts and identify unknown semantics.
- **Rehan (Studio and Verification)** Compatibility matrix, settings migration and gap approval view.
  - Verify delivery. Golden files, request/response tests, encoding and error cases.

**Acceptance** Supported interfaces pass golden tests. No silent breaking changes.

## 0.4 Electron / desktop

- **Akshay (Core and CLI)** Native Rust UI integration, state and settings adapters.
- **Rudraraj (Analysis)** Extract routes, menus, actions, state and event semantics.
- **Rehan (Studio and Verification)** Reconstruct selected screens and human review workflow.
  - Verify delivery. Two licensed desktop fixtures, functional workflows, settings and accessibility checks.

**Acceptance** Key declared workflows pass on Windows. Native output measured including helpers.

## 0.4.1 UI intelligence

- **Akshay (Core and CLI)** UI contract integration, native widget/event bindings.
- **Rudraraj (Analysis)** Extract UI structure and behavior, evidence and unknowns.
- **Rehan (Studio and Verification)** Editable UI inventory, layout/interaction review and licensed asset tracking.
  - Verify delivery. Check keyboard flows, focus, state transitions and evidence.

**Acceptance** Inventory covers required screens and actions. Human approves unknowns and asset usage.

## 0.4.2 UI verification

- **Akshay (Core and CLI)** Replay hooks, deterministic state and fixture integration.
- **Rudraraj (Analysis)** Diagnose workflow divergence and propose fixes.
- **Rehan (Studio and Verification)** Side-by-side workflow results, accessibility and tolerance settings.
  - Verify delivery. Replay key actions, verify focus/keyboard and agreed visual tolerances.

**Acceptance** Required interaction and accessibility cases pass. Mismatches accurately reported.

## 0.5 Runtime intelligence

- **Akshay (Core and CLI)** Runtime observation interface, artifact storage and replay integration.
- **Rudraraj (Analysis)** Correlate permitted file/registry/process/UI observations to requirements.
- **Rehan (Studio and Verification)** Trace viewer, consent and redaction controls.
  - Verify delivery. Repeatable sandbox traces, consent, redaction and resource limits.

**Acceptance** Repeatable traces linked to evidence. No unauthorized capture or execution.

## 0.5.1 Background service optimization

- **Akshay (Core and CLI)** Service lifecycle, event subscriptions, bounded worker pools and clean shutdown.
- **Rudraraj (Analysis)** Identify polling, redundant workers and safe event-driven alternatives.
- **Rehan (Studio and Verification)** Service status, resource budget and rollback controls.
  - Verify delivery. Measure idle/active CPU, RAM, wakeups, response time and shutdown.

**Acceptance** Reduced selected resource metric with equivalent responsiveness and safe shutdown.

## 0.5.2 Advanced resource optimization pilot

- **Akshay (Core and CLI)** Lazy startup, bounded caching, concurrency and binary-size tuning.
- **Rudraraj (Analysis)** Rank optimization hypotheses with workload constraints.
- **Rehan (Studio and Verification)** Resource comparison, tradeoff and acceptance review.
  - Verify delivery. Repeat startup, CPU, RAM, footprint and regression trials.

**Acceptance** At least one agreed metric improves beyond noise. No unacceptable regressions.

## 0.6 Authorized binary research

- **Akshay (Core and CLI)** Binary evidence adapter and behavior-contract integration.
- **Rudraraj (Analysis)** Analyze project-owned fixture metadata, imports and permitted observations. Mark unknowns.
- **Rehan (Studio and Verification)** Inspection view, authorization record and scope limitations.
  - Verify delivery. Verify isolated fixture behavior, license scope and no protection bypass.

**Acceptance** Project-owned compiled fixture reconstructed for defined behavior. Unknowns documented.

## 0.6.1 Hybrid reconstruction

- **Akshay (Core and CLI)** Combine evidence and supported interfaces. Retain approved original components.
- **Rudraraj (Analysis)** Resolve evidence conflicts and propose independent implementations.
- **Rehan (Studio and Verification)** Evidence provenance, retained component and gap review.
  - Verify delivery. Compare agreed behavior, interface boundaries and fallback.

**Acceptance** Hybrid fixture passes scoped tests. Retained proprietary components clearly declared.

## 0.7 Java and C#

- **Akshay (Core and CLI)** Type/exception/serialization mappings and interop bridges.
- **Rudraraj (Analysis)** Analyze Java and C# source, library use and typed behavior.
- **Rehan (Studio and Verification)** Adapter selection, type and compatibility review.
  - Verify delivery. One licensed fixture per adapter, error/serialization cases.

**Acceptance** Each claimed adapter passes its fixture suite. Unsupported libraries listed.

## 0.8 C/C++ incremental migration

- **Akshay (Core and CLI)** C ABI boundary, ownership/lifetime contracts and incremental Rust replacement.
- **Rudraraj (Analysis)** Identify safe module boundaries and semantic risks.
- **Rehan (Studio and Verification)** Mixed-language workspace, boundary and review view.
  - Verify delivery. ABI/layout, lifetime, error handling and memory-safety review.

**Acceptance** One mixed-language fixture passes ABI and behavior tests. Unsafe blocks justified.

## 0.8.1 Hardware compatibility pilot

- **Akshay (Core and CLI)** Supported API adapter, capability checks, vendor driver retention.
- **Rudraraj (Analysis)** Document supported interface and unsupported functions.
- **Rehan (Studio and Verification)** Read-only hardware status, compatibility disclosure and fallback.
  - Verify delivery. Test on declared hardware or simulator. Verify safe failure and no driver changes.

**Acceptance** Documented read-only integration works. No OEM replacement promise or firmware/driver modification.

## 0.9 Production hardening

- **Akshay (Core and CLI)** Stable artifact formats, recovery, installer and resource policies.
- **Rudraraj (Analysis)** Provider budgets, validated output, failure modes and data isolation.
- **Rehan (Studio and Verification)** Error UX, accessibility, installation and migration documentation.
  - Verify delivery. Full regression, dependency/license review, security and recovery drills.

**Acceptance** All supported fixtures pass. Zero unresolved critical/high release findings.

## 0.9.1 Self-improving intelligence

- **Akshay (Core and CLI)** Experiment registry, strategy versioning, gated rollout and rollback.
- **Rudraraj (Analysis)** Knowledge retrieval, prompt/model strategy experiments and provenance.
- **Rehan (Studio and Verification)** Feedback, experiment comparison, approval and rollback UI.
  - Verify delivery. Independent held-out evaluation, cost/latency/security and regression checks.

**Acceptance** One approved strategy improves defined metric. Held-out gates pass. Rollback drill succeeds.

## 0.9.2 Release candidate

- **Akshay (Core and CLI)** Versioned plugin SDK/adapter registry, reproducible build, packaging and recovery.
- **Rudraraj (Analysis)** Freeze provider configurations, supported adapter specs and model limitations.
- **Rehan (Studio and Verification)** End-to-end workflow, user guide and support disclosures.
  - Verify delivery. Clean-machine install, supported fixture matrix, security, benchmark and rollback validation.

**Acceptance** RC artifacts reproducible. All required checks and regression tests pass.

## 1.0 Stable Windows platform

- **Akshay (Core and CLI)** Stable CLI/core, versioned interfaces, export source/EXE/reports, package hashes/signing where feasible.
- **Rudraraj (Analysis)** Publish supported language scope, evidence and known gaps. Maintain approved knowledge.
- **Rehan (Studio and Verification)** Stable studio, onboarding, approvals, benchmark and export UX.
  - Verify delivery. Re-run release suite, publish evidence, support matrix, security and regression report.

**Acceptance** Pass all supported cases, resolve critical and high issues, document limitations and rollback, and record Akshay's release decision.

## Akshay review candidate checkpoint (22 December 2026)

The [implementation matrix](akshay-v1-core-matrix-2026-12-22.md) records working
bounded core foundations across later milestones, not completion of those
version gates. The review candidate starts from GitHub main adc246c1748a1c7e4bfe1f6b60850a2ee135dcdb with Rudraraj's inventory-v2/provider
changes and Rehan's three independent greeting evidence reports retained.
Akshay's author checkpoint passed 79 Rust Debug workspace tests and 15
focused Release tests, formatting and Clippy. Exact approved native fixture
source assembly, source bundles, evidence stores, supplied observation
comparison and source-only package do not run imported or generated apps.
Actual owned process lifecycle, lock-aware native verification/export, shared
consumer agreement, licensed behavioral fixtures, measured optimization,
general adapters and release acceptance remain open. Apache 2.0 selected for
project source; third-party/fixture provenance remains a release gate. HOLD.

## 26 December published checkpoint

See [Akshay integration checkpoint](akshay-integration-checkpoint-2026-12-26.md) and [security boundaries](../SECURITY.md) for current test evidence and limits. Commit `a73ecb6` passed both hosted jobs; this is not milestone acceptance. Formal v0.1 vertical slice remains HOLD; no V1.0 release.

## Fresh-source recovery checkpoint

The [fresh recovery command](fresh-recovery.md) offers a reviewed, source-only
restart preparation for unlocked failed or unfinished jobs. It keeps the old
journal and partial outputs intact. This is a partial v0.1.1 recovery
deliverable; OS-owned process-tree cancellation, authenticated terminal
evidence and same-job resume remain open.

## Experimental Windows static containment

The [opt-in contained static path](windows-contained-static.md) is a partial
v0.1.1 lifecycle deliverable for trusted native Python 3.13 on Windows.
Formal process-tree termination proof, explicit cancel/resume authorization,
container cleanup and independent cross-platform acceptance are still open.

## Static recovery inspection

The [retry-plan command and stop matrix](static-retry-plan.md) distinguish
reviewable pre-child failures from exhausted budgets, active locks, unfinished
actions and leftover output. This is a partial v0.1.1 deliverable, not a
terminal cancellation receipt or acceptance of a shared resume protocol.

## Durable fresh recovery lineage

The [fresh recovery lineage](fresh-recovery-lineage.md) now records the
historical old job prefix and new import identity before publishing a new
Imported event. The read-only inspection has no execution authority.
Partial v0.1.1 recovery progress; process-tree cancellation, authenticated
stop evidence, residual reconciliation and same-job resume remain open.

## Native single-job source packaging

The [native package workflow](native-source-package.md) produces an exact,
approved source-only package for the committed native greeting and rejects
unexpected build inputs. It is a narrow release-preparation deliverable,
not general Verify/Export, installation or v1.0 acceptance.


## Native single-job fixture verification

The [native single-job runner](native-single-fixture.md) extends the isolated
fixed-output Docker runner to the exact native single-job source package.
It retains the existing bundle plan digest, receipts and output. General
behavior parity, resource gates, executable export and V1.0 acceptance are open.

## Proposed post-V1.0 scope

The current agreed roadmap ends at 1.0. The separate
[Akshay V2 roadmap proposal](akshay-v2-roadmap-proposal.md) lists candidate
core milestones for review, not accepted product requirements or authorization
to advance before earlier gates close.

The scoped [native fixture evidence export](native-evidence-export.md) is implemented locally. See [v0.1 development checkpoint](../v0.1.md). Formal v0.1 acceptance remains HOLD; no general executable export or performance gate has been closed.

The [exact native Linux binary export](native-binary-export.md) and [20-pair startup evidence](native-greeting-benchmark-2026-12-27.md) advance the v0.1 vertical slice. General/independent behavior and bounded repair, reliable memory/cold-start measures and team acceptance remain open.

The [exact two-attempt native compile repair](native-bounded-repair.md) records a real E0308 failure, reviewed correction, exact binary parity and sandbox cleanup. This is the core fixed fixture repair observation, not general provider repair or integrated milestone acceptance.

The explicit native Verify/Export entry points and [integrated native handoff manifest](native-handoff.md) connect the exact greeting build, binary and fixed repair evidence without changing the v1 worker protocol. General adapter support, negotiated verification state, shared deployment and formal milestone acceptance remain open.

The exact [calibrated RSS retest](native-greeting-memory-2026-12-27.md) supplies nonzero measured per-child peak RSS and launch-to-exit timings for the fixed greeting. General private-byte/tree profiling and OS cold-cache comparison remain open.

The [differential CLI workflow](differential-cli.md) generalizes the fixed greeting verification path to digest-approved, existing zero-dependency translator drafts. It remains a separate native evidence protocol until shared worker/Studio state and acceptance contracts are agreed.

The [contained Windows static cancellation request](static-cancel.md) is a partial v0.1.1 milestone: explicit digest approval, owning-supervisor acknowledgement, preserved unfinished journal, and a fresh recovery fixture. Full process-tree termination receipt, general cancellation and same-job resume remain open.


The core-only [resource comparison](resource-pair-comparison.md), [lesson review](experience-store.md), [Job Object observation](static-cancel.md) and [string bundle assembly](bundle-string-assembly.md) advance v0.1.2, v0.1.3, v0.1.1 and v0.2 respectively, without closing milestone acceptance or shared producer/Studio review.
