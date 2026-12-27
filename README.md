# SoulForge

SoulForge is an early Windows development preview that analyzes a Python file,
translates a supported subset of string programs into Rust, and compares both
programs in Docker before exporting the Rust source.

**Current focus:** core integration and failure-safe fixture verification (development preview; no V1.0 release). Follow the
[daily TODO](TODO.md), [Days 3-7 handover](docs/days-3-7.md),
[Day 2 contracts](docs/day-2.md), and [milestone roadmap](docs/roadmap.md).

Latest published checkpoint: [`a73ecb6`](https://github.com/Aryabhatta001/SoulForge/commit/a73ecb6cc9aed4bb8962bbc42f43bcd805149339).
101 ordinary Rust tests passed in each Debug and Release profile, 28/28 Python
suites and static Studio checks passed; hosted Windows and isolated CI passed.
The Windows live Studio retry harness remains incomplete. See the [integration
checkpoint](docs/akshay-integration-checkpoint-2026-12-26.md) and [security boundaries](SECURITY.md).

## What works today

- Import one trusted Python file and produce a static symbol inventory.
- Generate a Rust draft and a behavior contract for supported string programs.
- Validate version 1 job and behavior contracts directly in Rust.
- Persist job state, input/artifact fingerprints, inventory IR and ordered events.
- Inspect status, IR and event history through native CLI commands.
- Inspect JSON jobs, analysis, contracts, and verification reports in Studio.
- Compare supported Python and Rust programs in isolated Linux containers and export a source ZIP through the legacy pipeline.
- Inspect provisional inventory v2 separately from the committed v1 IR, without launching a worker or changing a job.
- Guard static Analyze/Draft retries by committed source identity, revision and attempt limit; bound native worker capture and static deadline.
- Verify the exact two-module native greeting fixture with a locked build, observed sandbox settings and cleanup receipts.

The original supported single-file greeting passed legacy Docker verification and source export locally. The separate owner-approved two-file Python/native Rust greeting matched exact stdout (Hello, SoulForge! plus newline), empty stderr and exit 0. The fixture runner does not perform general native Verify/Export or promote v1 job state.

This is a development checkpoint, not release approval. General process-tree cancellation/resume, shared contracts and Studio v2 support, measured resource evidence, additional permitted fixtures, desktop packaging and broader adapters remain open.

## Build on Windows

Install stable Rust, MSVC Build Tools with the Windows SDK, and Python 3.13
with the Windows `py` launcher. Docker Desktop running Linux containers is
required for verification and export. Node.js is used for the Studio checks.

From PowerShell:

```powershell
git clone https://github.com/Aryabhatta001/SoulForge.git
Set-Location SoulForge
cargo build --workspace --locked
```

Cloning requires access to the GitHub repository. Run the following
commands from the repository root. Import, validation and job inspection run in
Rust. Analysis and drafting require Python; verification and export also use Docker.

## Run the greeting example

```powershell
.\target\debug\soulforge.exe init
.\target\debug\soulforge.exe validate schemas/example.json
.\target\debug\soulforge.exe import demo verification/greeting.py
.\target\debug\soulforge.exe status demo
.\target\debug\soulforge.exe analyze demo
.\target\debug\soulforge.exe ir demo
.\target\debug\soulforge.exe draft demo
.\target\debug\soulforge.exe validate workspace/artifacts/job-demo/draft/contract.json --kind behavior
```

At a terminal each command says what happened and which command comes next. Run
`soulforge` alone to see the steps in order, `status demo` to see how far a job
is, and `review demo` to read the Python source, the Rust draft and the expected
output in one place. Piped output, `--json` and exit codes are unchanged, and
`NO_COLOR` turns the colors off.

Expected stdout is `Hello, SoulForge!` followed by a newline, with empty stderr
and exit code zero. Review the imported source, generated
`workspace/artifacts/job-demo/draft/src/main.rs`, and the behavior contract
before approving execution.

Open [Studio](studio/index.html) in a browser and select `analysis.json` or
`draft/contract.json` under `workspace/artifacts/job-demo`. Studio is a local
report viewer; it does not run or approve jobs.

Run `init` once per workspace and choose a fresh ID for each import. Existing
jobs and reports are preserved. For another workspace, use `init PATH` and pass
`--workspace PATH` to each job command. Its parent directory must already exist.
Only the default `workspace/` is ignored by Git.

## Inspect saved jobs

```powershell
.\target\debug\soulforge.exe status demo --json
.\target\debug\soulforge.exe recovery-plan demo
.\target\debug\soulforge.exe events demo
.\target\debug\soulforge.exe ir demo
```

Status replays the saved events and checks input/artifact integrity. Failures
retain the last completed state. `recovery-plan` reports unfinished actions,
recorded failure, observed lock presence and uncommitted output as read-only
JSON. It never clears a lock, restarts a job or treats an uncommitted output
as a successful result. Records live under
`workspace/projects/job-demo/.soulforge/events/`; keep that directory with the job.
Use `track ID` to adopt an older untracked job. Adoption validates static artifacts
and does not infer verification from an existing archive. See the
[storage and interruption notes](docs/days-3-7.md#storage-and-state).

Additional draft read-only commands (not worker lifecycle authority):
- [attempt-plan](docs/attempt-plan.md) counts prior starts and inspection-budget exhaustion.
- [spec-plan](docs/app-spec-plan.md) validates a proposed AppSpec and binds a logical module plan to committed inventory and source.
- [Akshay core review packet](docs/akshay-core-review-2026-12-22.md) records proposed inventory decisions, job-stop planning and release HOLD.
- [inspect-inventory-v2](docs/inventory-v2-inspection.md) reads the producer's existing static inventory for an analyzed tracked job, validates the binding, and returns a separate draft report with authority: none. It does not generate inventory or modify v1 IR.

```powershell
.\target\debug\soulforge.exe inspect-inventory-v2 demo --workspace workspace
```

### Reviewed fresh-job recovery

When `recovery-plan` recommends `use_fresh_job` or `review_failure`, inspect
the old job's exact revision and source SHA-256 with `status --json`. A
[reviewed fresh import](docs/fresh-recovery.md) creates a distinct job containing
only the verified copied source:

```powershell
.\target\debug\soulforge.exe recover-fresh demo demo-recovered --approve --revision N --source-sha256 EXACT_HEX --workspace workspace
```

It never runs code, clears a preexisting lock, modifies old outputs, or proves
that an old process stopped. The new job starts at Imported, revision 1.
This is not same-job resume.
The static worker also attempts bounded cleanup of its directly owned child on
post-spawn errors; descendant termination remains unproven.

### Guarded static worker recovery

Only Analyze and Draft support the explicit [reviewed static retry](docs/static-retry-2026-12-23.md). Inspect a failed job and substitute its exact freshly reviewed revision and source SHA-256:

```powershell
.\target\debug\soulforge.exe status demo --json --workspace workspace
.\target\debug\soulforge.exe recovery-plan demo --workspace workspace
.\target\debug\soulforge.exe retry-static-plan demo --action analyze --workspace workspace
.\target\debug\soulforge.exe retry-static demo --action analyze --approve --revision N --source-sha256 EXACT_HEX --workspace workspace
```

The read-only [retry and stop policy](docs/static-retry-plan.md) reports the exact reviewed input and attempt budget, lock or residual blockers, and an advisory disposition. It grants no execution authority and does not alter existing recovery-plan JSON.

The fixed cap is three lifetime starts per job/action, including the initial start. Retry is only for eligible pre-child setup/spawn failures, not worker exits, unknown outcomes, changed source, stale review, leftover output or unresolved action/lock. [Bounded capture](docs/worker-capture-2026-12-23.md) retains at most 64 KiB per stdout/stderr stream, drains concurrently and rejects overflow. The [static deadline](docs/static-deadline-2026-12-23.md) is 60 seconds after successful spawn, with up to two seconds of direct-child reaping polls after a timeout. Timeout/ambiguous wait preserves the unfinished journal and blocks further starts; no whole-process-tree termination, general cancellation/resume or Verify/Export deadline is claimed.

For `status JOB --json`, successful output remains the committed project format; failed inspection returns a separate redacted [status diagnostic](docs/status-diagnostic.md) with exit 1. The proposed [resource evidence v2](docs/resource-evidence-v2-proposal.md) is for review only; v1 remains unchanged.

## Verify and export

With a trusted Docker engine running Linux containers, download the required
images once. Only pass `--approve` after reviewing the source, contract, and draft.

```powershell
docker pull python:3.13-slim
docker pull rust:1.90-slim
.\target\debug\soulforge.exe verify demo --approve
.\target\debug\soulforge.exe export demo --approve
```

Verification checks the Python output against the reviewed contract, compiles
Rust in a separate container, and compares stdout byte for byte. Both programs
must exit successfully with empty stderr. Export repeats verification and writes:

```text
workspace/artifacts/job-demo/verified.zip
```

The archive contains the Rust Cargo project, contract, analysis, verification
report, and SHA-256 checksums. It contains no executable. A failed comparison
prevents export. Recorded durations include container startup and compilation;
they are not performance benchmarks.

### Exact native fixture evidence (separate from legacy jobs)

After the exact approved bundle is imported, assembled and source-packaged as described in the [fixture-only runner guide](docs/native-fixture-runner.md):

```powershell
.\target\debug\soulforge.exe fixture-plan greeting --workspace workspace
.\target\debug\soulforge.exe verify-fixture greeting --workspace workspace --plan-sha256 EXACT_PLAN_SHA256 --approve
.\target\debug\soulforge.exe fixture-status greeting --workspace workspace
```

Use the current version 2 plan digest, not older evidence. The runner uses the pinned cached Rust image, checks the actual non-root/network-none/read-only bounded sandbox with no host mounts, runs the exact locked fixture, and requires stopped-container removal plus a separate absence check. The result binds sandbox and cleanup receipt SHA-256 values to the observed terminal identity. Read-only status rejects missing or changed receipts. Historical v1 receipts are not upgraded. [Separate original-Python comparison and owner provenance](docs/approved-greeting-parity-2026-12-23.md) records the exact approved two-file greeting parity, not a general adapter or executable export.

## Contract formats and supported inputs

| Format | Schema | Example |
| --- | --- | --- |
| Analysis job, version 1 | [Job schema](schemas/job.schema.json) | [Valid job](schemas/example.json), [invalid path](schemas/invalid.json) |
| Behavior contract, version 1 draft | [Behavior schema](schemas/contract.schema.json) | [Greeting contract](schemas/contract.json) |
| Worker outcome, version 1 draft | [Worker outcome schema](schemas/worker-outcome.schema.json) | [Worker failure fixture](schemas/worker-outcome.json) |

Use `validate FILE` for a job manifest or `validate FILE --kind behavior` for a
behavior contract. Validation checks format and evidence consistency. It does
not execute source or establish that verification or human approval occurred.

Use `validate FILE --json` when another tool needs a machine-readable result:

```powershell
.\target\debug\soulforge.exe validate schemas/example.json --json
```

```json
{"version":"1","kind":"job","valid":true,"diagnostics":[]}
```

A validation failure still exits with status 1 and returns `valid: false` with
one diagnostic. The diagnostic code is `read_failed`, `invalid_json`, or
`invalid_contract`; `message` is human-readable, and `line`/`column` appear only
when the parser provides a location. In JSON mode the validation report goes
to stdout, with no additional human-readable validation output. Command-line
argument errors still use the normal CLI error format.

The [draft worker outcome protocol](docs/worker-outcome.md) can be checked
locally with `validate FILE --kind worker-outcome`. No live worker emits that
report yet. The validator does not authorize completion, cancellation, or
retry.

Analysis accepts a single UTF-8 Python file up to 1 MiB. Translation accepts up
to 16 KiB without encoding declarations. The supported subset includes strings,
concatenation, simple f-strings, positional string functions with one return,
`print`, and the standard main guard. Define functions before printing. Imports,
file access, interactive input, loops, and arithmetic are outside this subset.

Job IDs contain 1–48 lowercase ASCII letters, digits, hyphens, or underscores,
starting with a letter or digit. Jobs use fixed `source.py` and `analysis.json`
paths and require both `read-input` and `write-report` permissions.

## Development checks

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked --release
cargo build --workspace --locked
py -3.13 -I verification/run_python_checks.py
py -3.13 -I verification/test_cli.py
node verification/studio.cjs
```

The runner executes all 21 standalone Python suites; the native CLI suite is separate. Both Windows and isolated CI jobs now use this full runner. To include live Docker tests in the eligible suites, set the variable first:

```powershell
$env:SOULFORGE_CONTAINER_TEST = "1"
py -3.13 -I verification/run_python_checks.py
py -3.13 -I verification/test_cli.py
```

The published core checkpoint [31c7c45](https://github.com/Aryabhatta001/SoulForge/commit/31c7c451f1986f62eca5c981f00965fbe1015428) passed **95/95 ordinary Rust tests in each Debug and Release profile**, formatting, all-target Clippy, build, 21/21 standalone Python suites, 10/10 Python CLI tests, Studio, and explicit approved native fixture/static retry/capture-deadline checks locally. Hosted [Checks run](https://github.com/Aryabhatta001/SoulForge/actions/runs/51329965769) completed successfully for this exact core commit (Windows and isolated jobs). These checks do not grant formal release acceptance.

[.env.example](.env.example) documents this optional setting. SoulForge does not
automatically load `.env` files. See [CONTRIBUTING.md](CONTRIBUTING.md) for review
and shared-contract checks and [SECURITY.md](SECURITY.md) for execution boundaries.

## Maintainers and ownership

The repository belongs to [Aryabhatta001](https://github.com/Aryabhatta001).

| Maintainer | Responsibilities |
| --- | --- |
| [Akshay Sharma — @Akshay82480sharma](https://github.com/Akshay82480sharma) | Lead maintainer; Rust core, CLI, shared contracts, integration, and release decisions |
| [Rudrarajsinh Rana — @Rudrarajsinh-Rana](https://github.com/Rudrarajsinh-Rana) | Python analysis, translation, and Python contract compatibility |
| [Mahammad Rehan Khatri — @Rehan-503](https://github.com/Rehan-503) | Studio and end-to-end verification coordination |

See [MAINTAINERS.md](MAINTAINERS.md) for responsibilities and handovers and
[CODEOWNERS](.github/CODEOWNERS) for review ownership. The dated `handoffs/`
bundle is a historical snapshot; current development happens at the repository root.

## License

This repository includes the selected Apache License 2.0 for project source. Fixture and third-party provenance remain separate release gates. The greeting fixture was written
for this project without external source. See the [workspace design](docs/adr/0001-workspace.md)
and [roadmap](docs/roadmap.md) for architecture and planned work.

Akshay core milestone matrix: [roadmap implementation and remaining gates](docs/akshay-v1-core-matrix-2026-12-22.md). Exact approved greeting source assembly, bounded supplied resource and lesson evidence, multi-file source bundles, observation comparison and reproducible source-only package are core checkpoints, not a released V1.0. The separate [fixture-only runner](docs/native-fixture-runner.md) builds the exact two-module Rust greeting with its lock in a pinned, isolated Docker image and matches fixed expected stdout; it does not promote the v1 job or execute arbitrary source.

## Experimental Windows static containment

See [the Windows contained static worker](docs/windows-contained-static.md)
for the opt-in native Python configuration, launch gate and limitations. Do
not use the Microsoft Store Python alias in this mode. Same-job resume and
general cancellation remain unaccepted.

### Durable fresh-recovery lineage

New recover-fresh operations also retain a bounded local lineage record before
committing the new Imported event. Inspect it without executing either job:

    soulforge fresh-recovery-status NEW --workspace workspace

See [fresh recovery lineage](docs/fresh-recovery-lineage.md) for exact event
identity checks, legacy compatibility, and limitations. This is not a
cancellation, termination, authentication, or resume receipt.

### Native single-job source package

An explicitly reviewed native greeting draft can now be packaged without
building or executing it:

    soulforge native-source-package-plan demo
    soulforge native-source-package demo --approve --manifest-sha256 SHA
    soulforge native-source-package-status demo

See [native source packaging](docs/native-source-package.md) for exact file
sets, manifest hashes, and restrictions. General Verify/Export remains separate.


### Native single-job fixture verification

For the exact reviewed project-owned greeting, after native source packaging:

    soulforge native-fixture-plan demo
    soulforge verify-native-fixture demo --approve --plan-sha256 SHA
    soulforge native-fixture-status demo

The plan binds the existing package to a distinct fixed offline Docker runner.
Only the hard-coded generated Rust greeting is built and run. The status
rechecks retained sandbox and cleanup receipts. No v1 Verify/Export event,
executable export, general parity or release approval is implied.
See [native single-job verification](docs/native-single-fixture.md).

### Native fixture evidence export

After exact native fixture verification, use `native-evidence-export-plan`, `export-native-evidence --approve --manifest-sha256 SHA`, and `native-evidence-export-status` with the job ID. See [local evidence export](docs/native-evidence-export.md) and [v0.1 development checkpoint](v0.1.md). No executable or release authority.

### Exact native Linux executable export

After verified local evidence export, use `native-binary-export-plan`, `export-native-binary --approve --plan-sha256 SHA`, and `native-binary-export-status` with the same job ID. See [binary export](docs/native-binary-export.md) and [20-pair greeting benchmark](docs/native-greeting-benchmark-2026-12-27.md). Only the previously verified Linux x86-64 greeting; not a general release.

### Bounded native greeting repair

After exact native binary export, use `native-repair-plan`, `verify-native-repair --approve --plan-sha256 SHA`, and `native-repair-status` with the job ID. See [exact bounded repair](docs/native-bounded-repair.md). A fixed type-mismatch compile failure is followed by one approved correction in isolated Docker; no general repair authority.

### Integrated exact native Verify and Export

Review the existing native fixture plan and use `verify ID --approve --native-sha256 PLAN_SHA` for the pinned offline native runner. After the exact evidence, binary and bounded-repair steps, review `native-handoff-plan ID --benchmark REPORT.json`; `export ID --approve --native-sha256 MANIFEST_SHA --benchmark REPORT.json` creates a single local 35-file handoff including consistent calibrated benchmark evidence. Recheck with `native-handoff-status ID`. See [native handoff workflow](docs/native-handoff.md). The explicit native path is separate from the unchanged legacy worker and does not promote the v1 job.

The separately approved [calibrated 20-pair memory retest](docs/native-greeting-memory-2026-12-27.md) measured 13.18x median fresh-process startup and 77.96% lower child peak RSS for the exact greeting only; it is not a general performance or cold-cache claim.

### General tracked CLI differential verification

For supported unverified zero-dependency translator drafts, review `differential-plan JOB` and invoke `verify JOB --approve --differential-sha256 SHA`. Review `differential-export-plan JOB` before `export JOB --approve --differential-sha256 SHA`; recheck with the corresponding status command. Both original Python and Rust must match the reviewed output in fixed pinned offline sandboxes. See [differential CLI workflow](docs/differential-cli.md). Existing legacy and exact greeting routes are preserved.

### Contained static cancellation (development)

For an opt-in Windows contained Analyze/Draft run, review `static-cancel-plan JOB` and use `cancel-static JOB --approve --request-sha256 SHA`. This requests cancellation only from the owning supervisor; its observed acknowledgement is not proof of termination. See [static cancellation](docs/static-cancel.md) for fresh recovery and limitations.


### v0.1.1–v0.2 development
See [retained Job Object accounting](docs/static-cancel.md), [paired resource comparison](docs/resource-pair-comparison.md), [local lesson review](docs/experience-store.md) and [bounded string bundle assembly](docs/bundle-string-assembly.md). These are partial core checkpoints; no formal acceptance or release.


## Contributing and review
All project changes use pull requests against main, incremental CodeRabbit review, the existing Windows/isolated CI and human maintainer approval. See [CONTRIBUTING.md](CONTRIBUTING.md). Bot reviews and development checkpoints are not stable release approval.
