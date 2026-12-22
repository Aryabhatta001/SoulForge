# SoulForge

SoulForge is an early Windows development preview that analyzes a Python file,
translates a supported subset of string programs into Rust, and compares both
programs in Docker before exporting the Rust source.

**Current focus:** Days 3-7 project/IR, events and storage. Follow the
[daily TODO](TODO.md), [current handover](docs/days-3-7.md),
[Day 2 contracts](docs/day-2.md), and [milestone roadmap](docs/roadmap.md).

## What works today

- Import one trusted Python file and produce a static symbol inventory.
- Generate a Rust draft and a behavior contract for supported string programs.
- Validate version 1 job and behavior contracts directly in Rust.
- Persist job state, input/artifact fingerprints, inventory IR and ordered events.
- Inspect status, IR and event history through native CLI commands.
- Inspect JSON jobs, analysis, contracts, and verification reports in Studio.
- Compare Python and Rust output in isolated Linux containers and export a ZIP.

The greeting fixture has passed live Docker verification and export locally.
The verifier remains experimental. Desktop packaging, automatic repair,
profiling, and broader language support are planned.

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

This is a private repository; cloning requires GitHub access. Run the following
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
cargo build --workspace --locked
py -3.13 -I verification/test_worker.py
py -3.13 -I verification/test_pipeline.py
py -3.13 -I verification/test_cli.py
node verification/studio.cjs
```

To include live Docker tests, set the variable before running both suites:

```powershell
$env:SOULFORGE_CONTAINER_TEST = "1"
py -3.13 -I verification/test_pipeline.py
py -3.13 -I verification/test_cli.py
```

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
