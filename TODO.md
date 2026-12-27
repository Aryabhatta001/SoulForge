# SoulForge daily TODO

Current focus: **Core integration, failure-safe static worker handling and exact fixture evidence**. Owners and current handles
are recorded in [MAINTAINERS.md](MAINTAINERS.md). Milestone gates remain in the
[roadmap](docs/roadmap.md); a finished daily task is not a release approval.

## Day 1 — Repository and foundation

- [x] Akshay: create the Cargo core/CLI workspace and local job workflow.
- [x] Akshay: create `Aryabhatta001/SoulForge` and push the initial source.
- [x] Akshay: run the greeting through live Docker verification and inspect the exported ZIP.
- [x] Akshay: publish `.env.example` with the optional Docker test setting.

## Day 2 — Draft contracts and ownership

- [x] Akshay: define acceptance criteria in [the Day 2 handover](docs/day-2.md).
- [x] Akshay: add typed Rust version 1 job and behavior contracts.
- [x] Akshay: validate job manifests in the Rust CLI without Python.
- [x] Akshay: add `validate --kind behavior`, a behavior JSON Schema and a greeting example.
- [x] Akshay: add shared job cases for Rust/Python compatibility and contract rejection tests.
- [x] Akshay: record maintainers and code ownership using Rudraraj's current handle, `@Rudrarajsinh-Rana`.
- [x] Akshay: record Rehan's handle, `@Rehan-503`, and assign Studio, verification and shared review ownership.
- [x] Akshay: pass formatting, Clippy, Rust, Python and Studio checks, including the live Docker pipeline test.
- [x] Akshay: review the implementation, README and Day 2 handover before publication.
- [x] Handover: Rudraraj reviews the draft job/behavior contracts for Python compatibility. (reviewed `worker.py`, `translate.py`, `pipeline.py` against `contracts.rs`; fixed `SyntaxWarning` rejection in `68fb0cc`)
- [x] Handover: Rehan (@Rehan-503) reviews the draft behavior example with Studio.

## Day 3 - Project identity and copied inputs

- [x] Akshay: define project, source snapshot and artifact identity types.
- [x] Akshay: move import into Rust, preserve exact input bytes and refuse existing jobs.
- [x] Akshay: check copied source identity before and after worker operations.
- [x] Rudraraj: add supported (`swap_args.py`) and unsupported (`keyword_arg.py`) call fixtures with pipeline tests. (commit 68fb0cc)

## Day 4 - Inventory IR

- [x] Akshay: build typed inventory IR from a matching Python analysis report.
- [x] Akshay: preserve symbol kinds, stable node IDs and source line references.
- [x] Akshay: expose the persisted IR through the native `ir` command.
- [x] Akshay: publish draft project, IR and event schemas with consistent examples.
- [x] Rudraraj: propose inventory v2 schema (entry points, CLI arguments, import classes, side effects, unknowns) and LF example JSON. (commits 11572c6, 9c36f2a)
- [x] Rudraraj: implement static inventory v2 AST analyzer (`intelligence/inventory.py`) with alias resolution, side-effect allowlist, and unknowns. (commit ac167df)

## Day 5 - State and events

- [x] Akshay: define allowed imported/analyzed/drafted/verified/exported transitions.
- [x] Akshay: record action starts, successes and failures without advancing failed jobs.
- [x] Akshay: persist the verified report and expose `status --json` and `events`.
- [x] Rudraraj: reject `SyntaxWarning` sources in `translate.py` with `line N:` errors and suppress `SyntaxWarning` during `worker.py` `analyze` parse. (commit 68fb0cc)
- [x] Rudraraj: add `worker.py` `inventory` action requiring prior `analyze` and immutable `inventory.json` output. (commit 26c7c6d)

## Day 6 - Local storage

- [x] Akshay: replay append-only event records across separate CLI processes.
- [x] Akshay: add per-job writer locks, atomic record publication and storage limits.
- [x] Akshay: reject changed artifacts and malformed or missing committed records.
- [x] Akshay: track legacy jobs using validated static artifacts without inferring verification.
- [x] Rudraraj: add stdlib-only provider interface, strict schema validator, secret redaction, and deterministic offline fake provider. (commits 5cefc41, 072193e, 65b7106)

## Day 7 - Integration and handover

- [x] Akshay: add state, storage, concurrency, corruption and CLI interoperability regressions.
- [x] Akshay: add Windows/Linux CI checks and the opt-in live native CLI Docker test.
- [x] Akshay: document commands, storage boundaries and interruption behavior in [the Days 3-7 handover](docs/days-3-7.md).
- [x] Akshay: pass the full local check (34 Rust and 26 Python tests, live Docker and Studio), then review the implementation and handover for publication.
- [x] Rudraraj: add regression tests for providers (`verification/test_providers.py`, 6 tests) and inventory v2/worker ordering (`verification/test_inventory.py`, 6 tests). (commits c1c2059, ae796de; `test_cli.py` blocked locally by missing Python 3.13)
- [x] Handover: Rudraraj reviews Python inventory/worker compatibility for the new native lifecycle. (reviewed `days-3-7.md`, `main.rs`, `project.rs`, `store.rs`, `worker.py`; `SyntaxWarning` fixed in `68fb0cc`; noted Windows `py -3.13` pin in `main.rs`)
- [x] Handover: Rehan reviews the new project/IR/event contracts for Studio integration.

## Next core work

- [ ] Akshay: address consumer review feedback before dependent integration.
- [ ] Akshay: plan diagnostics, cancellation and bounded recovery against the milestone gates.

- [x] Akshay: add opt-in versioned JSON diagnostics for native contract validation.
- [x] Akshay: expose a read-only recovery plan from the committed journal and output observations.
- [x] Akshay: add [reviewed fresh-source recovery](docs/fresh-recovery.md), preserving the old job and refusing existing destination or lock; no process is started.
- [x] Akshay: add direct-child cleanup on early static-worker setup/polling exit; the owned inert fixture passes, without treating descendants as terminated.
- [ ] Akshay: prove OS-owned process-tree termination before accepting in-place cancellation or resume; do not treat a fresh-job receipt as termination evidence.
- [x] Akshay: classify worker launch, exit and rejected-report failures without recording raw worker output.
- [x] Akshay: publish a draft worker outcome contract and validate it in Rust without running a worker.
- [x] Akshay: add the offline CLI acceptance gate for outcome non-promotion, lock preservation and input integrity.
- [ ] Akshay: review and negotiate the worker outcome protocol before wiring it into runtime handling.
- [ ] Akshay: implement bounded retry and cancellation only after process and artifact boundaries are verifiable.

- [x] Akshay: summarize prior timing samples against a verified job via native read-only benchmark-report.

- [x] Akshay: provide revision-tagged committed behavior review data through native review-plan.

- [x] Akshay: expose a read-only attempt-budget inspection with committed starts and exhaustion; runtime enforcement remains pending.
- [x] Akshay: publish a proposed AppSpec v1 fixture, validation and inventory-bound read-only module planning; general approval and producer/Studio integration remain pending; exact approved greeting source assembly is implemented separately.
- [x] Akshay: prepare proposed inventory-v2 field decisions and job-stop table in [the local core review packet](docs/akshay-core-review-2026-12-22.md); consumer agreement remains pending.
- [x] Akshay: add a pure command-construction test preserving Windows Python 3.13 launcher selection.
- [x] Akshay: record Apache 2.0 selection and user-reported team agreement; canonical local LICENSE added, third-party/fixture provenance and release HOLD unchanged.

## Teammate queue

- [x] Rudraraj: add a supported string-function fixture and an unsupported-input case, with pipeline tests. (commit 68fb0cc: swap_args and keyword_arg fixtures, SyntaxWarning rejection, tests in test_pipeline.py and test_worker.py)
- [x] Rehan: check the expected greeting output in Studio and add a fixture-based viewer check (`verification/studio.cjs`, reads `schemas/contract.json`; pending review).
- [x] Akshay: select the repository license (Apache 2.0; repository LICENSE).
- [ ] Akshay: record the release decision after independent review and verify third-party/fixture provenance.

## Rudraraj next

- [x] Rudraraj: propose inventory v2 (entry points, CLI arguments, import classes, side effects, unknowns) as `intelligence/proposals/inventory-v2.md` with sample JSON, for Akshay and Rehan to agree. (commits 11572c6, 9c36f2a: proposal doc and reformatted LF example JSON)
- [x] Rudraraj: add a provider interface with a deterministic fake provider and tests (`intelligence/providers/`, `verification/test_providers.py`). (commits 5cefc41, 072193e, 65b7106, c1c2059: stdlib-only interface, schema validator, redaction, fake provider, 6 tests)
- [x] Rudraraj: implement inventory v2 after the sample is agreed. (commits ac167df, 26c7c6d, ae796de: `intelligence/inventory.py`, `worker.py` `inventory` action requiring prior `analyze`, 6 regression tests; `test_cli.py` blocked locally by missing Python 3.13)

## Follow-up after Day 7 (from the 21 Dec work plans)

- [ ] Akshay: record accept/defer/reject for each inventory field and the Windows Python 3.13 requirement; add a regression test for each changed behavior.
- [ ] Akshay: specify job-stop behavior (diagnostic fields, retry limit, cancellation) with a transition table of last committed state, retained files and next allowed action.
- [ ] Akshay: prepare the release decision after reviewing Rehan's evidence and Rudraraj's fixture permissions; resolve the repository license; record go/hold tied to a reviewed commit.
- [x] Rudraraj: close the local test gap (confirm Python 3.13, build the CLI, repeat the native lifecycle test) or send Akshay the exact blocker. (verification/evidence/05-rudraraj-local-test-gap.md: `py -3.13` missing, CLI returns exit 103; 79 Rust, 31 Python 3.12, Studio passed; Docker skipped)
- [x] Rudraraj: check inventory compatibility on one permitted fixture and list the fields Rust and Studio still need to review. (verification/evidence/06-rudraraj-inventory-compatibility.md: `compat-greeting` run on `greeting.py` with ordering rejection verified)
- [x] Rudraraj: prepare repair evidence (swap_args supported, keyword_arg rejected) and propose a stopping rule for repeated diagnostics. (verification/evidence/07-rudraraj-repair-evidence.md)
- [x] Rehan: finish the Studio viewer review of the greeting contract and request a teammate review (verification/evidence/01-studio-greeting-review.md).
- [x] Rehan: cross-check one job end to end between CLI and Studio (verification/evidence/02-cli-studio-crosscheck.md).
- [x] Rehan: collect independent release evidence for the greeting fixture and send Akshay a verification report (verification/evidence/03-release-evidence.md).

## Rudraraj roadmap progress (Python-side modules; not release approval)

- [x] 0.1.1 Repair and recovery (Python side): diagnostic classification, minimal `SyntaxWarning` patch proposals, and 4-condition stopping rule (`intelligence/repair.py`, `verification/test_repair.py`, 5 passed; commit `159a10a`).
- [x] 0.1.2 Memory profiling comparator: raw baseline/candidate stats on identical machine/workload, separated from unverified hypotheses (`intelligence/profiling.py`, `verification/test_profiling.py`, 2 passed; commits `c68765b`, `02660e1`).
- [x] 0.1.3 Experience memory (Python side): project-scoped `LessonRecord` / `ExperienceStore` with approval, immutable revocation, and no cross-project leakage (`intelligence/experience.py`, `verification/test_experience.py`, 1 passed; commit `55f0c9b`).
- [x] 0.2 Multi-file Python: static package/import graph analyzer, cycle detection, and unsupported dependency reporting (`intelligence/multifile.py`, `verification/test_multifile.py`, 3 passed; commits `b36e246`, `c2d142e`).
- [x] 0.2.2 Dependency optimization mapper: capability/alternative/gap mapping without invented equivalence and prohibited-package blocking (`intelligence/dependencies.py`, `verification/test_dependencies.py`, 2 passed; commit `4d0a10c`).
- [x] 0.3 JavaScript / Node static analyzer: imports (`node_builtin`/`relative`/`npm_package`/`native_addon`), promises, events, errors, side effects, and unknowns (`intelligence/node_inventory.py`, `verification/test_node_inventory.py`, 2 passed; commits `40e608c`, `ae1db81`).
- [x] 0.3.1 Compatibility engine: strict observable-contract comparison classifying `breaking`, `non_breaking`, and `unknown` differences (`intelligence/compatibility.py`, `verification/test_compatibility.py`, 4 passed; commits `6b04641`, `52b127a`).
- [x] 0.4 Electron / desktop analyzer: `BrowserWindow`, routes, menus, `ipcMain`/`ipcRenderer` channels, and security unknowns (`intelligence/desktop_inventory.py`, `verification/test_desktop_inventory.py`, 1 passed; commits `75265a2`, `0776579`).
- [x] 0.4.1 UI intelligence inventory: static UI components, actions, unapproved assets, and dynamic handler unknowns (`intelligence/ui_inventory.py`, `verification/test_ui_inventory.py`, 1 passed; commits `0431377`, `a7a062d`).
- [x] 0.4.2 UI verification comparator: workflow step divergence and missing accessible name checks (`intelligence/ui_verify.py`, `verification/test_ui_verify.py`, 1 passed; commits `5e409bd`, `fd51d82`).
- [x] 0.5 Runtime intelligence correlator: permitted `file`/`registry`/`process`/`ui` observation linking and unauthorized rejection (`intelligence/runtime_traces.py`, `verification/test_runtime_traces.py`, 1 passed; commits `808ca4d`, `ef8b922`).
- [x] 0.5.1 Background service audit: static polling loop and worker spawn detection with `measured_savings: None` (`intelligence/service_audit.py`, `verification/test_service_audit.py`, 1 passed; commit `f6a5ec7`).
- [x] 0.6.1 Hybrid reconstruction conflict resolver: static vs observed conflict reporting and retained proprietary declarations (`intelligence/hybrid.py`, `verification/test_hybrid.py`, 1 passed; commit `af26065`).
- [x] 0.7 Java and C# static analyzers: packages/namespaces, imports/usings, types, methods, side effects, JNI/`DllImport` unknowns, and third-party libraries (`intelligence/jvm_dotnet_inventory.py`, `verification/test_jvm_dotnet_inventory.py`, 2 passed; commits `d9f6f23`, `c8e95d3`).
- [x] 0.8 C/C++ boundary scanner: `#include`, `extern "C"` ABI boundaries, symbols, and unsafe/semantic risks (`intelligence/cpp_inventory.py`, `verification/test_cpp_inventory.py`, 1 passed; commit `5747e7a`).
- [x] 0.8.1 Hardware compatibility validator: read-only interface check rejecting `firmware_write`/`driver_modify`/`oem_replace` (`intelligence/hardware_spec.py`, `verification/test_hardware_spec.py`, 1 passed; commit `77fb71a`).
- [x] 0.9.1 Self-improving strategy experiment evaluator: metric threshold, held-out gate, provenance, and rollback drill enforcement (`intelligence/experiments.py`, `verification/test_experiments.py`, 2 passed; commits `3ce2940`, `ce7da78`).
- [x] Offline Python verification runner: runs all 21 standalone Python suites (`verification/run_python_checks.py`, 21/21 passed in 9.45s on Python 3.12.10; commit `ca98b32`; excludes `test_cli.py`, which requires `py -3.13`).
- [x] 24 Dec follow-up — Fixture provenance draft & v2 wrapper response: re-verified SHA-256 hashes of `swap_args.py`, `keyword_arg.py`, and `inventory-v2.example.json`, confirmed Python 3.13 still absent, and recommended `kind` + `job_id` + `revision` + `source.sha256` + `inventory_sha256` for new consumer wrappers (`verification/evidence/09-rudraraj-fixture-provenance-and-v2-response.md`; commit `6b84cdb`; contributor license confirmation by `@Rudrarajsinh-Rana` still required).
- [x] Unified offline workflow: connects `inventory.py`, `translate.py`, `repair.py`, and optional `providers.Provider` without mutating inputs (`intelligence/workflow.py`, `verification/test_workflow.py`; commits `e2f1cb3`, `23c28dd`).
- [x] Adapter & multi-file fixture suites: 5 multi-file Python fixtures (`verification/fixtures/multifile/`, `verification/test_multifile_fixtures.py`; commit `3f26558`) plus 3 Node, 1 Java, 1 C#, and 1 C/C++ fixture (`verification/fixtures/{node,java,csharp,cpp}/`, `verification/test_adapter_fixtures.py`; commit `87223c7`).
- [x] 0.4 Electron desktop fixtures & 0.6 authorized binary metadata inspector: 2 desktop fixtures (`verification/fixtures/desktop/`, `verification/test_desktop_fixtures.py`; commit `57fdb48`) and header-only metadata inspector requiring authorization + `license_ref` (`intelligence/binary_metadata.py`, `verification/test_binary_metadata.py`; commit `1f96993`). Full runner re-verified: **26/26 standalone Python suites passed in 9.81s** on Python 3.12.10.
- [x] 0.9 hardening & 0.9.2 frozen module snapshot: combined check on `1f96993` (`cargo fmt`, `cargo clippy`, `cargo test` **95/95** passed / 4 ignored, `node verification/studio.cjs` passed, Python **26/26** passed) and SHA-256 snapshot of all 26 `intelligence/**/*.py` files (`verification/evidence/10-rudraraj-hardening-and-rc-readiness.md`; commit `f604c10`; disposition **HOLD**).
- [x] Python 3.13 blocker closed: `Python 3.13.17` installed; `py -3.13 -I verification/test_cli.py` passed (**9/9**, 1 Docker skip, `4.798s`), `py -3.13 -I verification/run_python_checks.py` passed (**26/26**, `12.78s`), and `cargo test --workspace --locked -- --ignored` passed (**4/4**, `65.05s`) (`verification/evidence/11-rudraraj-python-313-verified.md`; commit `8876b43`).
- [x] Live Docker verification passed (`SOULFORGE_CONTAINER_TEST=1`, `python:3.13-slim` + `rust:1.90-slim`): `py -3.13 -I verification/test_pipeline.py` (**13/13**, 0 skipped, `2.545s`) and `py -3.13 -I verification/test_cli.py` (**10/10**, 0 skipped, `10.716s`) (`verification/evidence/12-rudraraj-live-docker-verified.md`).
- [ ] Still open (team/release gates): measured pilots (`0.2.1`, `0.5.2`), personal contributor provenance sign-off in `09-rudraraj-fixture-provenance-and-v2-response.md`, and joint Akshay/Rehan review + `1.0` Go/Hold decision.

## Rehan Studio and verification progress (not release approval)

- [x] Rehan: display `version`, `target`, and `stderr` (`""` when empty, `"not provided"` when absent) in Studio's behavior-contract view with regression checks (`studio/index.html`, `verification/studio.cjs`; commit `6669b0b`; pending review).
- [x] Rehan: add read-only `worker_outcome_inspection` Studio mock (`authority: none`, distinct committed state vs. reported outcome, match-error lines, no action buttons) with 4 synthetic fixtures under `verification/fixtures/studio/` and regression checks (`verification/studio.cjs`; commit `6669b0b`; pending review).
- [x] Rehan: record fixture provenance, SHA-256 hashes, git authors, and test references in `verification/fixtures/README.md` (commit `8f62a2a`; license/origin confirmation pending from owners).
- [x] Rehan: record independent reproduction of commit `e1d4fd7` (`verification/evidence/04-reproduction-e1d4fd7.md`: 81 Rust tests incl. 2 `#[cfg(unix)]` symlink tests vs 79 on Windows, `fmt`, `clippy`, non-Docker Python and Studio passed; live Docker `test_pipeline.py` 13/13 and `test_cli.py` 10/10 run by Rehan, pasted by him; `gh` not rechecked).
- [x] Rehan: draft inventory v2 consumer review with static `studio/index.html` rejection trace and wrapper-naming question (`verification/evidence/08-inventory-v2-consumer-review.md`; commit `8f62a2a`).
- [ ] Rehan: confirm the draft 11-field table in `verification/evidence/08-inventory-v2-consumer-review.md`. (Browser status recorded in section 4, commit `9cb7487`: the raw example is rejected with `Choose a valid SoulForge job or report up to 16 MB.`; the table and canonical wrapper are still draft.)
- [x] Rehan: re-check the Studio fixtures. Hashes and authorship for all 17 are in `verification/fixtures/README.md` section 3. Mutation testing found and closed a gap in the committed-state assertions for `cancelled` and `mismatch` (commit `9ca2c21`). Licence is still not confirmed.
- [x] Rehan: live CLI-to-Studio consumer check `verification/studio_live.cjs`. It drives the real CLI through import, analyze, inventory v2, draft, Docker verify and export, plus a killed analyze, a real bounded static retry with budget exhaustion, and changed source. Results: 28 checks pass without Docker, 30 with Docker; added to the CI `isolated` job (`verification/evidence/13-rehan-live-studio-consumer.md`; pending review).
- [x] Rehan: independent reproduction of the PDF-pinned commit `0b722aa` on Linux from a clean `git archive` tree: fmt, Clippy, Rust 97 passed / 4 ignored, ignored 4/4, Python 3.13.17 21/21, `test_worker`/`test_pipeline`/`test_cli` with and without live Docker, Studio (`verification/evidence/14-reproduction-0b722aa.md`). Windows not reproduced.
- [x] Rehan: matched process-tree sampler `verification/resource_sampler.py`, which includes helpers, alternates order, runs warm/cold and refuses behavior mismatches, with 8 tests in `verification/test_resource_sampler.py`. Raw greeting samples are preserved (`verification/evidence/15-rehan-matched-resource-samples.md`). The native v1 evidence could not be produced: the candidate exits within about 1 ms, below v1's whole-millisecond sample rule. No performance claim.
- [ ] Akshay: decide the resource evidence v1 resolution for sub-2 ms runs (microsecond fields or a post-exit final sample), or agree a longer licensed benchmark workload (see evidence 15).
- [x] Akshay (local review candidate): implement a typed JSON diagnostic on stdout when `status --json` fails closed (for example `source changed`), so Studio can show the reason instead of the generic invalid-file message (see evidence 13).
- [ ] Rehan: run `verification/studio_live.cjs` on Windows (`py -3.13`) before adding it to the Windows CI job.
- [x] Rehan: v0.1.3 Studio experience-ledger view (read-only `list-lessons` / `record-lesson` report) showing provenance, statuses and the reuse source `none`. Live checks cover approval to retain, revoke (approval plus digest), replay, rejection of free-text fields, cross-project isolation (including a relabelled copy) and stale after export; 38 live checks pass with Docker (`verification/evidence/16-rehan-experience-ledger-view.md`; pending review).
- [x] Rehan: v0.2 Studio module-graph view (`graph-plan` / `bundle-graph`: order or cycle, dependency blockers, unknowns, module table) and adapter-registry view. The independent oracle agrees with the analyzer's graph on all 5 multi-file fixtures. The bundle greeting matches between the original (sandboxed, 3 of 3 runs) and native Rust; original behavior is recorded for all 5 fixtures. 33 live checks pass, 43 with Docker (`verification/evidence/17-rehan-multifile-review.md`; pending review).
- [ ] Rudraraj: per-module inventory classifies the local `pkg.fmt` as `third_party` in `basic_pkg` (recorded as `expectedFailure` in `verification/test_multifile_independent.py`). Also needed: JSON/CSV and filesystem fixtures with expected behavior, and the multifile fixture licence confirmation.
- [ ] Akshay: a multi-file Rust path beyond the exact greeting (none of the 5 fixtures can be compared with Rust); optionally import edges in the `graph-plan` output, and a decision on a bounded source-text command for the Studio source browser.
- [ ] Akshay / Rudraraj / Rehan: agree lesson reuse semantics (approved reuse, recorded reuse source, reject, rollback, privacy deletion). The core has none yet, so the 0.1.3 gate "approved lesson reused with evidence" can't be met.
- [x] Rehan: confirm the synthetic `verification/fixtures/studio/*.json` files. All 19 hand-written synthetic fixtures (including the 4 worker-outcome files) are confirmed as written by Rehan for SoulForge with no external source, Apache 2.0, and may be used, modified and distributed with SoulForge (`verification/fixtures/README.md` section 3.7, exact hashes, commit `e73f354`). The 3 captured core outputs wait on Akshay.
- [ ] Rehan: follow up on owner provenance/licence confirmations listed in `verification/fixtures/README.md` (Rudraraj and Akshay).

The dated `handoffs/` bundle remains a historical snapshot. Develop against the
repository root and use the current maintainer and TODO files for handover.

## Core continuation checkpoint (main integration; not a release)
See [Akshay core V1.0 matrix](docs/akshay-v1-core-matrix-2026-12-22.md) for implemented and outstanding gates. Local exact fixture assembly, evidence stores, scoped bundle import/assembly, compatibility comparator, experiment proposals and source-only package implemented; the exact two-module lock-aware Linux fixture runner has passed, and exact approved greeting Python/Rust stdout/exit parity is complete; v1 lock-aware Verify/Export, general parity/adapters, independent team fixtures and version release acceptance remain open. Do not mark formal release gates complete.

## Combined main test checkpoint (23 Dec; published core, local evidence, not release)

- [x] Akshay: test current combined GitHub main `652b49c` with Rust Debug/Release, all Python 3.13 suites, Studio, isolated Docker, parallel lifecycle and duplicate import cases. See [hard-test evidence](docs/combined-hard-test-2026-12-23.md).
- [x] Akshay: wire all 21 standalone Python suites into both existing CI jobs; exact runner passed in both modes.
- [x] Akshay: publish reviewed core changes on main at [31c7c45](https://github.com/Aryabhatta001/SoulForge/commit/31c7c451f1986f62eca5c981f00965fbe1015428); clean commit local checks: 95/95 ordinary Rust tests each Debug and Release, fmt/Clippy/build, Python 21/21, CLI 10/10, Studio and explicit opt-in fixtures passed.
- [x] Akshay: hosted [Checks run](https://github.com/Aryabhatta001/SoulForge/actions/runs/51329965769) completed successfully for core commit 31c7c45 (Windows and isolated jobs).
- [ ] Akshay / Rehan: record shared CI/consumer review separately; hosted checks are not formal release acceptance.
- [ ] Shared: inventory v2 producer works alongside native v1 IR, but the Studio consumer correctly rejects v2 until its distinct contract is approved and implemented.

Existing teammate ownership and release gates remain unchanged.

## Provisional inventory v2 Rust consumer (23 Dec; published core, local evidence)

- [x] Akshay: add separate read-only draft v2 inspection against tracked v1 job/source; see [consumer draft](docs/inventory-v2-inspection.md). No v1 IR or job-state change.
- [ ] Akshay / Rudra / Rehan: review producer-consumer semantics, choose canonical wrapper, agree v2 limits/unknowns and independently validate Studio support before runtime integration. No formal contract approval or release claim.

## Provisional bounded static retry (23 Dec; published core, local evidence)

- [x] Akshay: add explicit reviewed static no-child retry with exact source/revision and fixed three-start cap; separate spawn and wait diagnostics. See [local retry policy](docs/static-retry-2026-12-23.md).
- [ ] Shared: review fixed policy and exact diagnostics; negotiate authenticated worker/run identity, owned process-tree termination and cancellation, true bounded recovery/resume, and residual artifact reconciliation. No general retry or release acceptance.

## Bounded worker capture (23 Dec; published core, local evidence)

- [x] Akshay: bound retained Rust worker stdout/stderr to 64 KiB per stream, drain concurrently, refuse overflow and preserve unfinished journal on ambiguous capture; see [capture policy](docs/worker-capture-2026-12-23.md).
- [ ] Shared: owned process-tree supervision, wall-time/cancellation and residual reconciliation still require negotiated protocol and evidence. No general resource-bound or release claim.

## Static worker deadline (23 Dec; published core, local evidence)

- [x] Akshay: enforce fixed monotonic static worker deadline, owned direct-child termination attempt, and fail-closed unfinished journal when descendants or pipe closure remain unproven. See [deadline policy](docs/static-deadline-2026-12-23.md).
- [ ] Shared: prove process-tree termination, residual reconciliation and approved resume; Verify/Export timeout and general cancellation remain open.

## Owner-approved exact greeting parity (23 Dec; published core, local evidence)

- [x] Akshay: record owner-reported project authorship and Apache 2.0 permission for specified fixtures; execute only exact approved two-file original Python greeting in pinned local sandbox and compare with locked native Rust fixture. Both output/exit observations match; see [parity evidence](docs/approved-greeting-parity-2026-12-23.md).
- [x] Akshay: scoped independent review of exact owner-approved greeting parity and static deadline precision passed.
- [ ] Shared: Rudra/Rehan provenance confirmations, real matched resource evidence, additional licensed fixtures, behavior adapters, general Verify/Export and formal release review remain open.

## Native fixture v2 evidence integrity (23 Dec; published core, local evidence)

- [x] Akshay: require actual pre-start Docker sandbox projection and bind stopped-container cleanup/absence receipt before exact native fixture success; inspect status fail-closed on missing or changed receipts. V1 evidence remains historical; new v2 approval digest required. See [native fixture runner](docs/native-fixture-runner.md).
- [ ] Shared: general supported fixtures, verified v1 Verify/Export, independent release evidence and team acceptance remain open.

Current documentation index: [README](README.md), [maintainers](MAINTAINERS.md), [roadmap](docs/roadmap.md), [contributing checks](CONTRIBUTING.md), [security boundaries](SECURITY.md). No V1.0 release.

## Local core follow-up — 26 December 2026

- [x] Merge latest team main `a0a4561` into the local Akshay branch while preserving the existing CLI redesign.
- [x] Implement [status diagnostic v1](docs/status-diagnostic.md) with focused CLI regressions; Rehan consumer display and independent review remain open.
- [x] Draft [resource evidence v2](docs/resource-evidence-v2-proposal.md) resolution for short runs. Contract agreement, producer/consumer implementation and real matched evidence remain open.
- [ ] Confirm shared inventory-v2 wrapper with Rudraraj and Rehan (keep raw v1/v2 distinct; use explicit kind, job ID, revision and nested source hash in inspection wrapper).
- [ ] Obtain exact fixture provenance, complete owned process-tree cancellation/resume and general Verify/Export; formal v0.1 and V1.0 remain HOLD.
- [x] Add opt-in declared import-edge report without changing default v1 graph or bundle output; Studio consumer remains Rehan-owned.
- [x] Recheck 18/18 exact owner-confirmed fixture hashes: [Akshay reconciliation](docs/akshay-fixture-reconciliation-2026-12-26.md). Existing permission receipt remains authoritative for those exact bytes; shared provenance still open.

- [x] Run [combined Windows integration checkpoint](docs/akshay-integration-checkpoint-2026-12-26.md): 101 ordinary Rust tests per profile, 28/28 Python suites, static Studio, CLI 9 passed/1 skip. Live Windows Studio harness blocked at its empty-PATH spawn assumption; Rehan review pending.

- [x] Push latest Akshay core and documentation at `a73ecb6` and verify [Windows and isolated hosted CI](https://github.com/Aryabhatta001/SoulForge/actions/runs/51978892362), both PASS.
- [x] Recheck current [SECURITY.md](SECURITY.md), root docs and all tracked Markdown paths; relative file-link audit passed. Keep dated handoffs and evidence unchanged. Full security acceptance remains open.

- [x] Akshay: reproduce the Microsoft Store Python broker escape and reject
  aliases in the [experimental Windows static containment path](docs/windows-contained-static.md).
- [ ] Akshay: complete independent Windows containment/dependency review,
  explicit cancellation request lifecycle, termination receipts and same-job resume.

- [x] Akshay: expose read-only [static retry plan and stop matrix](docs/static-retry-plan.md), sharing the native retry/start checks; no cancellation or resume authority.
- [ ] Shared: approve exact run identity, cancellation signaling, OS-owned terminal and residual receipts; independently test before enabling state changes.

- [x] Akshay: persist and inspect [fresh recovery lineage](docs/fresh-recovery-lineage.md), bound to exact prior journal prefix and new import event; status remains advisory.
- [ ] Shared: accept authentic run-stop and residual receipts before in-place cancellation/resume; local recovery lineage is not a substitute.

- [x] Akshay: reject unexpected inputs in exact native drafts; implement [single-job native source-only package](docs/native-source-package.md), manifest approval and reinspection. No compilation or v1 verification/export claim.


## Native single-job fixture follow-up

- [x] Akshay: bind the exact native source-only package to a distinct v2 fixture plan; require the job writer lock, explicit digest approval, fixed cached Docker image, bounded sandbox, exact output, and terminal cleanup receipts.
- [x] Akshay: exercise the native single-job fixture and preserve the existing two-file fixture protocol and output; status refuses mismatched receipt identities.
- [ ] Akshay: general lock-aware Verify/Export, executable publication and independent release evidence remain open; exact fixture output match is not general parity or acceptance.
- [ ] Akshay: review the [proposed post-V1.0 core milestones](docs/akshay-v2-roadmap-proposal.md) before adopting V2 interfaces; existing version gates remain unchanged.

- [x] Akshay: separate owner-approved exact single-file original Python and generated Rust output/exit parity passed in local isolated Docker; [evidence](docs/native-single-fixture.md). General differential runner, resource metrics, export and formal acceptance remain open.

- [x] Akshay: implement [exact local native fixture evidence export](docs/native-evidence-export.md) with digest approval, lock, exclusive destination, exact source/receipt hashes and status tamper rejection. General Verify/Export remains open.
- [ ] Shared: [v0.1 development checkpoint](v0.1.md) remains HOLD pending formal integrated behavior, repair, benchmark, human export and independent acceptance.

- [x] Akshay: exact [Linux greeting executable export](docs/native-binary-export.md), bounded bytes, prior artifact digest, explicit plan approval and receipt reinspection.
- [x] Akshay: owner-approved [20-pair greeting startup comparison](docs/native-greeting-benchmark-2026-12-27.md), all stdout/exit checks pass. This first memory run was inconclusive; later calibrated exact retest and fixed repair are documented below. General benchmark, OS cold-cache startup and shared acceptance remain open.

- [x] Akshay: exact [two-attempt native compile repair](docs/native-bounded-repair.md) passes a real E0308 failure and one reviewed correction with matching binary/stdout and checked cleanup, without modifying the job.
- [ ] Shared: general provider/worker repair and integrated Studio acceptance, general private-memory/process-tree and OS cold-cache measurements and agreed release evidence remain open.

- [x] Akshay: route native Verify and Export through the explicit reviewed digest option and publish the [integrated exact handoff](docs/native-handoff.md); actual pinned Docker end-to-end and tamper tests pass.
- [ ] Akshay/shared: negotiate the general worker/Studio verification report, lifecycle and native job transition rather than reusing legacy timing or parity fields.

- [x] Akshay: [calibrated exact greeting memory retest](docs/native-greeting-memory-2026-12-27.md) (20 pairs, all parity checks, real touched-allocation calibration, separated RSS observations). General resource methodology, cold-cache and shared acceptance remain open.

- [x] Akshay: final exact export includes the [calibrated benchmark receipt](docs/native-handoff.md), validates all 20 pairs/medians, and binds 35 files under one explicit human-reviewed digest; actual Release isolated regression passed.

- [x] Akshay: implement generalized digest-approved [differential Verify/Export](docs/differential-cli.md) for supported single-file zero-dependency translator drafts; two independent newly authored sample programs produced matching real Python/Rust output and verified 23-file exports. 264 ordinary test executions passed. The additional explicit Release mismatch test passed: wrong-original and wrong-rust outputs both failed closed without a successful result or export. Shared producer/consumer review and formal v0.1 acceptance remain open.

- [x] Akshay: implement revision-bound [contained static cancellation requests](docs/static-cancel.md) with digest approval, owning-supervisor acknowledgement and an inert Windows helper/leaf recovery regression. General terminal process-tree proof, approved same-job resume and shared consumer agreement remain open.


## Akshay v0.1.1–v0.2 core continuation
- [x] Retained Windows Job Object empty-accounting observation before close.
- [x] Read-only signed paired v1 resource comparison with exact evidence binding.
- [x] Local lesson evidence acknowledgement with stale/revoked/tamper refusal.
- [x] Approved bounded multi-file string assembly and integrity status; no execution.
- [ ] Authenticated terminal receipt, residual reconciliation, same-job resume, real matched tree measurements, approved lesson reuse, independent licensed multi-file parity and config/JSON/CSV/filesystem adapters. Formal gates remain HOLD.

See [27 December v0.2 core checkpoint](docs/akshay-v02-core-checkpoint-2026-12-27.md) for exact scoped test evidence.


## PR-only contribution and automated review
- [x] Add repository-controlled CodeRabbit review config, contributor rules and PR template for review.
- [ ] Verify CodeRabbit and both CI jobs on the PR head; independent maintainer approval before merge.
- [ ] Record and apply reviewed GitHub main branch protection / ruleset administratively, then verify enforcement (no direct push, human approval, required observed checks).
