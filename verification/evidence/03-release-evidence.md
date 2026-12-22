# Independent Release Evidence — Greeting Fixture

- **Date:** 2026-12-22
- **Phase A commit:** `b2d4b9a` (`main`, clean working tree)
- **Phase B commit:** `8b5ab57` (`main`, clean working tree)
- **Prepared by:** Rehan (`@Rehan-503`)
- **For:** Akshay Sharma (`@Akshay82480sharma`) — release decision
- **Fixture:** `verification/greeting.py` (SHA-256 `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5`, 105 bytes)
- **Recommendation:** **HOLD** (see gaps below)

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
./target/debug/soulforge status evidence-1 --json --workspace /tmp/sf-evidence
```

- Current state: **`drafted`** (`revision: 5`, `active_action: null`, `last_error: null`, **`verification: null`**).
- Artifacts present: `analysis.json` (395 B), `draft/src/main.rs` (212 B, SHA-256 `66bbf497585cdb4ea48d4930b337697adb6c3fe13b46939eaebcce29fe0ca960`), `draft/Cargo.toml` (98 B), `draft/contract.json` (376 B).
- **Not yet run (human approval required):**
  ```bash
  ./target/debug/soulforge verify evidence-1 --workspace /tmp/sf-evidence --approve
  ./target/debug/soulforge export evidence-1 --workspace /tmp/sf-evidence --approve
  ```
- Because those two commands were not run yet, `/tmp/sf-evidence/artifacts/job-evidence-1/verified.zip` does **not** exist yet. No `unzip -l` or archive checksum verification was performed for `evidence-1`.

### 4. Fixture permission and origin check

| Location | What is recorded | What is missing |
| --- | --- | --- |
| `README.md` (lines 170–173) | *"A repository license has not yet been selected. The greeting fixture was written for this project without external source."* | No repository license selected. |
| `MAINTAINERS.md` (lines 27–28) | *"Source ownership assignments do not grant a software license. A repository license has not yet been selected."* | No `LICENSE` file in repository root. |
| `verification/fixtures/` | Contains `job-manifests.json`, `keyword_arg.py`, `swap_args.py`. | No `verification/fixtures/README.md` recording fixture provenance/permissions (including `keyword_arg.py` and `swap_args.py`). |

### 5. GitHub CI & branch protection (read-only `gh`)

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
| `evidence-1` `verify --approve` & `export --approve` | `verified`/`exported` + `verified.zip` checked | Still `drafted`, `verification: null`, no ZIP | **Missing** |
| Greeting fixture origin/permission | Recorded origin & license | Origin recorded in `README.md`; no repo `LICENSE` or `fixtures/README.md` | **Partial / Missing license** |
| CI on latest `main` commit (`8b5ab57`) | `Checks` green | `✓ Checks` (`1m14s`) | Pass |
| Branch protection on `main` | Enabled | HTTP 404 `Branch not protected` | **Missing** |

## Skipped checks, limitations, and open gaps

1. **Manual `evidence-1` approval & ZIP inspection not completed:** `verify evidence-1 --approve` and `export evidence-1 --approve` require human approval and were not executed by the agent. Re-run after approving to populate the verification report and `unzip -l` / checksum results.
2. **Branch protection not enabled on `main`** (`HTTP 404: Branch not protected`).
3. **No repository license selected** and no `verification/fixtures/README.md` documenting provenance/permissions for `keyword_arg.py` and `swap_args.py`.
4. **Python version note:** Live suites ran on `Python 3.14.10` locally (CI pins `3.13`).
5. This is an evidence report for Akshay's review, **not** a release approval.

## Recommendation for Akshay

**HOLD** until:
1. Human approval is given and `evidence-1` completes `verify --approve` + `export --approve` with `verified.zip` contents and checksums checked.
2. Repository license is selected (and fixture provenance/permissions are documented).
3. Branch protection is configured on `main` (or the gap is explicitly accepted).
