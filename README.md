# SoulForge

Akshay (@Akshay82480sharma) develops the Rust core and CLI, Rudraraj (@ru-2008)
develops the Python analysis and translation pipeline, and Rehan develops Studio
and coordinates verification. See the [team assignments and roadmap](docs/roadmap.md).

This Windows preview inventories Python files and translates a small subset
of Python string programs to Rust. Studio is a local browser viewer.
The Docker verifier and ZIP exporter are experimental. The full desktop
application, broader language support and automatic repairs remain planned.

## Try the Windows preview

Extract the entire ZIP into a trusted folder. Keep the executable beside
intelligence and schemas. Install Python 3.13 with the Windows py launcher.
From PowerShell in the extracted folder, run the following commands.

```powershell
.\soulforge.exe init
.\soulforge.exe validate schemas/example.json
.\soulforge.exe import demo verification/greeting.py
.\soulforge.exe analyze demo
.\soulforge.exe draft demo
```

For development, build from the project root with stable Rust, MSVC Build
Tools and the Windows SDK using `cargo build --workspace --locked`.
Replace `.\soulforge.exe` with `.\target\debug\soulforge.exe` in each example.

Open [Studio](studio/index.html) in a browser. Select analysis.json or
draft/contract.json under workspace/artifacts/job-demo. The sample prints
`Hello, SoulForge!` followed by a newline. Inspect draft/src/main.rs and
compare the expected output with the source before approving a run.

Run init once per workspace. Its parent must exist. For another location,
pass the new directory after init and use --workspace with each job command.
Use a fresh ID for each import. Existing jobs and reports are preserved.
Only the default workspace is ignored by Git.

## Verify and export

These commands require a trusted Docker engine running Linux containers
and the two images below. Pulling the images requires network access.
Only approve a job after reviewing its source, contract and Rust draft.

```powershell
docker pull python:3.13-slim
docker pull rust:1.90-slim
.\soulforge.exe verify demo --approve
.\soulforge.exe export demo --approve
```

Verify compares the original output with the contract, compiles the Rust
source in a separate container and checks the output byte for byte.
Both runs must exit successfully with empty stderr. Export repeats the
checks and writes workspace/artifacts/job-demo/verified.zip with Cargo
source, reports and SHA-256 checksums. This bundle contains no executable.
A failed comparison or missing Docker installation prevents export.
The recorded times include container startup and Rust compilation.

## Supported inputs

Analysis accepts a single UTF-8 Python file up to 1 MiB. Translation accepts
up to 16 KiB without encoding declarations. It supports strings, concatenation,
simple f-strings, positional string functions with one return, print and the
standard main guard. Define functions before printing. Imports, file access,
interactive input, loops and arithmetic are outside the translation subset.

[Job version 1](schemas/job.schema.json) uses lowercase letters, digits, hyphens
and underscores in IDs up to 48 characters, starting with a letter or digit.
The worker reads source.py under projects/job-ID and writes analysis.json
under artifacts/job-ID. It requires both permissions and rejects extra fields.
[The invalid example](schemas/invalid.json) attempts to leave the project directory.
The greeting fixture was written for this project without external source.
Akshay has yet to select a repository license.

See [development checks](CONTRIBUTING.md), [security](SECURITY.md)
and the [workspace design](docs/adr/0001-workspace.md).
