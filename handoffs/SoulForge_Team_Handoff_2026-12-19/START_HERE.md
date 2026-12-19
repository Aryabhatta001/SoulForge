# SoulForge team handoff | 19 December 2026

Extract the ZIP before using it. Project contains the working source snapshot. Greeting_Workspace contains the actual job Akshay imported, analyzed and drafted. Open your named brief in Assignments. Make changes in Project and send your changed files or commit and test results to Akshay.

## Akshay's run

The Rust CLI built successfully. The greeting contract predicts one line: Hello, SoulForge! followed by LF, with empty stderr and exit code 0. The source and generated Rust were reviewed. Rust formatting, Clippy, both CLI tests, four Python worker tests, eight pipeline tests and the Studio smoke check passed. The pipeline suite skipped its opt-in live Docker test.

CLI verify and export were also attempted directly. Both exited 1 because Docker was unavailable. Release verification is pending. This handoff contains the draft and test inputs. A verified export is still outstanding.

## Resume verification (Akshay)

From Project, with a trusted Linux-container Docker engine and Python 3.13 available, run:

~~~powershell
cargo build --workspace --locked
docker pull python:3.13-slim
docker pull rust:1.90-slim
.\target\debug\soulforge.exe verify greeting --workspace ..\Greeting_Workspace --approve
.\target\debug\soulforge.exe export greeting --workspace ..\Greeting_Workspace --approve
~~~

After both succeed, inspect Greeting_Workspace/artifacts/job-greeting/verified.zip. Check that verification.json reports passed and the archived files match checksums.json before recording release approval.
