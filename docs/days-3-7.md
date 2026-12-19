# Days 3-7 - Project/IR, events and storage

Owner: Akshay Sharma, [@Akshay82480sharma](https://github.com/Akshay82480sharma).
The execution guide assigns project/IR to Days 3-4 and events/storage to Days
5-7. This implements that Rust/core work package against the current preview.
It does not record teammate approval or completion of a product milestone.

## Acceptance criteria

1. Native import copies one trusted UTF-8 input, records its identity, and
   preserves existing jobs. Editing the original file does not alter the copy.
2. Native analysis completion accepts only a matching worker report and builds
   inventory IR with typed symbol kinds, stable IDs and valid source lines.
3. The CLI exposes persisted status, IR and ordered event JSON without Python.
4. Completed actions follow the state machine. Worker failures, changed inputs,
   malformed reports and missing approvals never establish a successful state.
5. Separate CLI processes reload records consistently. Concurrent writers cannot
   publish to the same job, committed files are not overwritten, and corrupt or
   missing committed records fail validation.
6. A legacy job can be tracked without trusting an existing ZIP as verification.
7. The full local suite passes, including native CLI Python interoperability and
   live Docker verification/export with archive checksum checks.

## Delivered by day

| Day | Rust/core deliverable |
| --- | --- |
| 3 | `SourceSnapshot`, project/artifact identity, native import and input integrity checks |
| 4 | `ProjectIr`, typed inventory symbols, source locations and the native `ir` command |
| 5 | Job state transitions, started/succeeded/failed events, persisted verification report |
| 6 | Bounded append-only journal, single-writer lock, atomic record publication and legacy adoption |
| 7 | Native CLI integration, regression coverage, Windows/Linux CI wiring and handover |

The IR covers inventory information supplied by the existing Python worker:
functions, asynchronous functions, classes, imports and import-from statements.
It is not a complete semantic representation, call graph or multi-file project.
Translation remains the same constrained Python string subset.

## CLI workflow

From the repository root after `cargo build --workspace --locked`:

```powershell
.\target\debug\soulforge.exe init
.\target\debug\soulforge.exe import demo verification/greeting.py
.\target\debug\soulforge.exe status demo
.\target\debug\soulforge.exe analyze demo
.\target\debug\soulforge.exe ir demo
.\target\debug\soulforge.exe draft demo
.\target\debug\soulforge.exe status demo --json
.\target\debug\soulforge.exe events demo
```

Use a fresh ID if `demo` already exists. Review the copied source, behavior
contract and Rust draft before `verify demo --approve` or `export demo --approve`.
Those commands still require a trusted Linux Docker engine and the images in
the [README](../README.md). Every job command accepts `--workspace PATH`.

Native import, validation, status, events, IR inspection and tracking do not
need Python. Analyze/draft/verify/export continue to use the trusted Python
worker; verification and export additionally require Docker.

### Existing jobs

```powershell
.\target\debug\soulforge.exe track existing-id
.\target\debug\soulforge.exe status existing-id --json
```

Tracking validates source and any existing analysis/draft, then records an
`adopted` event. It can establish imported, analyzed or drafted state. It never
establishes verified/exported state or trusts an old archive's claim. An existing
archive is preserved and prevents a new export to that filename. Worker actions
automatically adopt older untracked jobs before starting; read-only inspection
asks for explicit tracking if no journal exists.

## Storage and state

```text
workspace/
  projects/job-demo/
    job.json
    source.py
    .soulforge/
      events/00000001.json
      events/00000002.json
      ...
      lock                    # present only while a native writer holds it
  artifacts/job-demo/
    analysis.json
    draft/
    verified.zip             # only after successful worker export
```

Each event has a version, contiguous sequence, job ID and Unix timestamp in
milliseconds. Import/adoption establishes the source snapshot. Analysis success
stores the inventory IR. Later successful actions add artifact fingerprints;
verification success also stores its checked report. Status is reconstructed by
replaying the committed events and checking source and artifact bytes on disk.

Normal transitions are imported -> analyzed -> drafted -> verified -> exported.
Export can also run directly from drafted state because the worker re-verifies
the job. Re-verification is allowed, including after export, without downgrading
exported state. A failed action retains the last completed state and stores an
error. Refused actions, such as missing approval or an invalid transition, do not
append a started/success event. `active_action` describes an unfinished recorded
action, not proof that an operating-system process is still running.

Only one native writer can hold a job's exclusive lock. A record is written and
synced to a temporary file, then published with a same-directory hard link that
fails if its committed filename exists. Regular `.pending-` files are uncommitted
and ignored by replay. This requires a filesystem with hard-link support, such
as NTFS or ext4. Directory entries are not fsynced portably, so full power-loss
durability is not promised.

There are at most 512 committed records, 32 MB per record and 64 MB per journal.
Before starting, the writer reserves room for a result and two event slots.
Inputs remain limited to 1 MiB and artifacts to 16 MB each. Direct symbolic
links, Windows reparse entries and unexpected journal entries are rejected.

### Interruption and trust boundaries

After a killed process or failed disk write, a started action, lock or partial
output may remain. Inspect `events` and preserve the files. Never remove a lock
while its writer could be active; a fresh imported job is the supported restart
path. Automatic resume, stale-lock recovery and partial-output repair remain
future work. If an output was written but recording failed, it is not promoted
to a successful state merely because the file exists.

The store requires a trusted local workspace and no hostile concurrent writers.
Locks coordinate native CLI writers; direct Python-worker calls bypass this
journal. File fingerprints detect accidental changes, not an attacker rewriting
both metadata and content. Host input parsing remains subject to the boundaries
in [SECURITY.md](../SECURITY.md). Imported/generated programs are never executed
on the host by the native lifecycle.

## Draft interfaces and review

| Interface | Schema | Offline example |
| --- | --- | --- |
| Project status | [Project schema](../schemas/project.schema.json) | [project.json](../schemas/project.json) |
| Inventory IR | [IR schema](../schemas/ir.schema.json) | [ir.json](../schemas/ir.json) |
| Ordered events | [Events schema](../schemas/events.schema.json) | [events.json](../schemas/events.json) |

The examples use timestamp zero and describe a consistent analyzed greeting job;
they are fixtures, not a live run or human approval. Native replay additionally
validates transitions, event identity, artifact sets and IR/source consistency.
The existing job and behavior formats remain version 1 and are unchanged.

Rudraraj (@Rudrarajsinh-Rana) reviews worker/inventory compatibility. Rehan
(@Rehan-503) reviews project/IR/events for Studio consumption. Studio currently
continues to display its existing job, inventory, contract and verification JSON;
new state/event views are a separate consumer task.

## Validation

Run the checks in [CONTRIBUTING.md](../CONTRIBUTING.md). Build the CLI before
`verification/test_cli.py`; `SOULFORGE_CLI` may point the suite at another built
binary. `SOULFORGE_CONTAINER_TEST=1` enables its live verify/export test and the
existing live pipeline test. This is an environment variable, not an `.env` loader.

Local Windows results:

- Rust formatting and Clippy with warnings denied passed.
- `cargo test --workspace --locked`: 34 tests passed.
- `cargo build --workspace --locked` passed.
- Python worker: 6 tests passed, including the 32 shared job cases.
- Python pipeline: 10 tests passed with live Docker export enabled, no skips.
- Native CLI lifecycle: 10 tests passed with live Docker verification/export
  enabled, no skips. The suite checks persisted verification evidence and the
  exported archive's checksums.
- The Unicode workspace regression first reproduced a Windows worker-output
  encoding failure. Launching the worker with `-X utf8` fixed it; the complete
  native CLI suite then passed, including the Unicode path and string case.
- Existing Studio smoke checks passed. Documentation links resolve and all
  schema/example files parse as JSON; native replay matches the offline examples.

Unix-only symbolic-link tests are wired into Linux CI and were not executed on
the Windows host. These are local author results; CI and independent consumer
review remain separate. No performance benchmark or release approval is claimed.
