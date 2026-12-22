# Independent Release Evidence — Greeting Fixture

- **Date:** 2026-12-22
- **Phase A commit:** `b2d4b9a` (`main`, clean working tree)
- **Phase B commits:** `8b5ab57` (initial report), `33a0444` (Phase B completion, `main`, clean working tree)
- **Prepared by:** Rehan (`@Rehan-503`)
- **For:** Akshay Sharma (`@Akshay82480sharma`) — release decision
- **Fixture:** `verification/greeting.py` (SHA-256 `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5`, 105 bytes)
- **Recommendation:** **HOLD** (see remaining gaps below)

## Toolchain & Docker images

- `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- `Python 3.14.10`
- Docker server `29.10.2`
- Local reviewed images (already present; no `docker pull` needed):
  - `python:3.13-slim` (`608ead88b4be`, `179MB`)
  - `rust:1.90-slim` (`7fa728f3678a`, `1.23GB`)

## Commands run and outcomes

### 1. Build

```bash
cargo build --workspace --locked
```
- Result: `Finished dev profile [unoptimized + debuginfo] target(s) in 0.02s` (exit `0`).

### 2. Live Docker test suites (`SOULFORGE_CONTAINER_TEST=1`)

```bash
SOULFORGE_CONTAINER_TEST=1 python3 -I verification/test_pipeline.py -v
SOULFORGE_CONTAINER_TEST=1 python3 -I verification/test_cli.py -v
```

- `test_pipeline.py`: **Ran 13 tests in 0.794s — OK** (skipped: **0**). Includes `test_real_bundle` (live Docker verification and ZIP export of `greeting.py`).
- `test_cli.py`: **Ran 10 tests in 2.141s — OK** (skipped: **0**). Includes `test_live_verify_export_and_persisted_evidence` (live Docker verify/export through native CLI).

### 3. Manual job `evidence-1` (`/tmp/sf-evidence`)

```bash
./target/debug/soulforge init /tmp/sf-evidence
./target/debug/soulforge import evidence-1 verification/greeting.py --workspace /tmp/sf-evidence
./target/debug/soulforge analyze evidence-1 --workspace /tmp/sf-evidence
./target/debug/soulforge draft evidence-1 --workspace /tmp/sf-evidence
```

Human approval runs executed by Rehan (`@Rehan-503`):
- First `verify evidence-1 --workspace /tmp/sf-evidence --approve` (events `#6`–`#7`)
- `export evidence-1 --workspace /tmp/sf-evidence --approve` (events `#8`–`#9`, wrote `verified.zip`)
- Second `export --approve` attempt refused: `"cannot Export a job in state Exported"` (expected state-machine guard).
- Second `verify evidence-1 --workspace /tmp/sf-evidence --approve` (events `#10`–`#11`, updated `status.verification` without downgrading state from `exported`).

Human review note:
> Rehan inspected the draft contract.json and main.rs after the first verify/export run and before the second verify run; both matched the expected greeting.

Current state (`status evidence-1 --json --workspace /tmp/sf-evidence`):
- **`state`: `exported`**, `revision: 11`, `active_action: null`, `last_error: null`.
- **`stdout_sha256`:** `a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9`
  - Confirmed against `printf 'Hello, SoulForge!\n' | sha256sum`:
    ```text
    a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9  -
    ```
- **Verification runs recorded** (single-run container timings, include container startup and Rust compilation — **not** benchmarks):

| Run | Where recorded | Status | `python_container_ms` | `rust_build_and_run_container_ms` |
| --- | --- | --- | --- | --- |
| 1st `verify --approve` | event `#7` | `passed` | `329.34` | `449.32` |
| Re-verify inside `export --approve` | `verified.zip:verification.json` | `passed` | `176.76` | `288.57` |
| 2nd `verify --approve` | event `#11` & current `status.verification` | `passed` | `223.15` | `283.68` |

### 4. Exported ZIP inspection and checksum check (`/tmp/zipcheck`)

Archive path: `/tmp/sf-evidence/artifacts/job-evidence-1/verified.zip` (never executed anything from it).

```text
Archive:  /tmp/sf-evidence/artifacts/job-evidence-1/verified.zip
  Length      Date    Time    Name
---------  ---------- -----   ----
      212  2026-12-22 11:35   src/main.rs
       98  2026-12-22 11:35   Cargo.toml
      376  2026-12-22 11:35   contract.json
      426  2026-12-22 11:35   verification.json
      396  2026-12-22 11:35   analysis.json
      437  2026-12-22 11:35   checksums.json
---------                     -------
     1945                     6 files
```

- **Inside the ZIP (6 files):** Rust source (`src/main.rs`), `Cargo.toml`, `contract.json`, `verification.json`, `analysis.json`, and `checksums.json`.
- **Not inside the ZIP:** No compiled binary/executable, no benchmark data, and no `source.py`.
- **ZIP SHA-256 (`sha256sum verified.zip`):** `70190465effe997b865437b53c8fe8c20867008df1225209934c3cf7da0586fb` (1899 B) — **matches** `archive` artifact in `status --json`.

| File | Extracted SHA-256 | `checksums.json` | Disk / `status --json` SHA-256 | Result |
| --- | --- | --- | --- | --- |
| `src/main.rs` | `66bbf497585cdb4ea48d4930b337697adb6c3fe13b46939eaebcce29fe0ca960` | Match | Match (`rust`, 212 B) | Match |
| `Cargo.toml` | `11f5af78758227df6b17bda8dbdf31dbe530d93d82db7017ba1e80face25af8d` | Match | Match (`cargo`, 98 B) | Match |
| `contract.json` | `1b6b5bbf16137c1c8af9fc7d9f1916c5a702a2f49e9f9596fc1cd1031ad6cd2f` | Match | Match (`contract`, 376 B) | Match |
| `verification.json` | `a1146c9d5305badc7ff28e6707415734047982de9e2fca17fda9c19992a23b5c` | Match | Not stored as a separate artifact (snapshot of export-time re-verify) | Match (`checksums.json`) |
| `analysis.json` | `43fdb9356275fc2012667e9adc2ca9d08b1e094f211f80fbd6f9ea291b162c85` (396 B) | Match | `53931011eff150430cb5b8e0789c2ffc587de3c13642e0f5180fa43b71c1190b` (395 B) | **Expected serialization diff** |
| `checksums.json` | `70e51b304e6c59988da8e21433ba7d2ab4991c0ab710123f389352e090960280` (437 B) | — (self) | — | Present |

**Cause of `analysis.json` size/hash difference (395 B on disk vs. 396 B in ZIP):**
- `intelligence/worker.py` writes `analysis.json` to disk with `json.dump(report, stream, indent=2)` (unsorted keys, **no** trailing newline → 395 B).
- `intelligence/pipeline.py` re-serializes `analysis` using `encoded(analysis)` (`json.dumps(value, indent=2, sort_keys=True).encode("ascii") + b"\n"`) when building `verified.zip` (sorted keys, **adds** trailing `\n` → 396 B).
- Diff confirmed only two changes: `"version"` key moved from first to last inside `"job"`, and a trailing `\n` added at EOF.

### 5. Fixture permission and origin check

| Location | What is recorded | What is missing |
| --- | --- | --- |
| `README.md` (lines 170–173) | *"A repository license has not yet been selected. The greeting fixture was written for this project without external source."* | No repository license selected. |
| `MAINTAINERS.md` (lines 27–28) | *"Source ownership assignments do not grant a software license. A repository license has not yet been selected."* | No `LICENSE` file in repository root. |
| `verification/fixtures/` | Contains `job-manifests.json`, `keyword_arg.py`, `swap_args.py`. | No `verification/fixtures/README.md` recording fixture provenance/permissions (including `keyword_arg.py` and `swap_args.py`). |

### 6. GitHub CI & branch protection (read-only `gh`)

```bash
gh run list --limit 5
```
```text
STATUS  TITLE           WORKFLOW  BRANCH  EVENT  ID          ELAPSED  AGE
✓       docs(todo):...  Checks    main    push   5098590...  1m14s    about 4...
✓       docs(verifi...  Checks    main    push   5098498...  1m23s    about 1...
✓       feat(studio...  Checks    main    push   5079143...  1m19s    about 1...
✓       docs(todo):...  Checks    main    push   5058927...  1m22s    about 1...
✓       docs(todo):...  Checks    main    push   5052473...  1m27s    about 2...
```
- Latest commit on `main` (`8b5ab57`, `docs(todo):...`): **`Checks` passed** in `1m14s`.

```bash
gh api repos/Aryabhatta001/SoulForge/branches/main/protection
```
```text
HTTP 404: Branch not protected
```
- **Branch protection is NOT enabled** on `main` (check **Settings → Branches** on GitHub).

## Expected vs. Actual summary

| Check | Expected | Actual | Status |
| --- | --- | --- | --- |
| `cargo build --workspace --locked` | Exit `0` | Exit `0` (`0.02s`) | Pass |
| `test_pipeline.py` (`SOULFORGE_CONTAINER_TEST=1`) | All pass, 0 skipped | 13/13 OK, 0 skipped | Pass |
| `test_cli.py` (`SOULFORGE_CONTAINER_TEST=1`) | All pass, 0 skipped | 10/10 OK, 0 skipped | Pass |
| `evidence-1` `verify --approve` & `export --approve` | `exported`, `status: passed`, `verified.zip` checked | `exported` (rev 11), `passed`, ZIP SHA-256 matches `archive` | Pass |
| `stdout_sha256` matches `Hello, SoulForge!\n` | `a4f65dc0...3ae7efe9` | `a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9` | Pass |
| Second `export --approve` refused | Refused in `exported` state | Refused (`"cannot Export a job in state Exported"`) | Pass |
| `checksums.json` matches extracted ZIP files | All 5 listed files match | All 5 match (`analysis.json` differs from disk due to key sort + trailing `\n`) | Pass (with noted diff) |
| Greeting fixture origin/permission | Recorded origin & license | Origin recorded in `README.md`; no repo `LICENSE` or `fixtures/README.md` | **Partial / Missing license** |
| CI on `main` (`8b5ab57`) | `Checks` green | `✓ Checks` (`1m14s`) | Pass |
| Branch protection on `main` | Enabled | HTTP 404 `Branch not protected` | **Missing** |

## Skipped checks, limitations, and open gaps

1. **One input only:** Only `verification/greeting.py` was verified end-to-end in Docker here.
2. **No compiled binary and no benchmark:** `verified.zip` contains source and evidence only (no executable); recorded container durations are single-run, include container startup and Rust compilation, and are **not** performance benchmarks.
3. **Human review timing:** Rehan inspected `contract.json` and `main.rs` after the first `verify`/`export` run and before the second `verify` run (not before the very first `--approve`).
4. **`analysis.json` serialization mismatch:** Disk copy (395 B) vs. ZIP copy (396 B) due to `sort_keys=True` and trailing `\n` in `intelligence/pipeline.py`.
5. **Branch protection not enabled on `main`** (`HTTP 404: Branch not protected`).
6. **No repository license selected** and no `verification/fixtures/README.md` documenting provenance/permissions for `keyword_arg.py` and `swap_args.py`.
7. **Python version note:** Live suites ran on `Python 3.14.10` locally (CI pins `3.13`).
8. This is an evidence report for Akshay's review, **not** a release approval.

## Recommendation for Akshay

**HOLD** until:
1. Repository license is selected (`LICENSE` file added).
2. Fixture provenance/permissions are documented in `verification/fixtures/README.md`.
3. Branch protection is configured on `main` (or the gap is explicitly accepted).
