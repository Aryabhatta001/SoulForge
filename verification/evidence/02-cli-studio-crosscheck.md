# CLI vs. Studio Cross-Check Report

- **Date:** 2026-12-22
- **Commit:** `e87733f` (`main`, clean tracked state)
- **Author:** Rehan (`@Rehan-503`)
- **Job IDs:** `xcheck-1` (`verification/greeting.py`), `xcheck-fail` (`verification/fixtures/keyword_arg.py`)
- **Workspace:** `/tmp/sf-xcheck` (raw CLI outputs saved under `/tmp/sf-xcheck-out/`)

## Toolchain

- `cargo 1.100.1 (3acc79c0c 2026-11-05)`
- `Python 3.14.10`
- `node v26.15.1`

## Commands run

```bash
cargo build --workspace --locked
./target/debug/soulforge --help
./target/debug/soulforge init /tmp/sf-xcheck

./target/debug/soulforge import xcheck-1 verification/greeting.py --workspace /tmp/sf-xcheck
./target/debug/soulforge analyze xcheck-1 --workspace /tmp/sf-xcheck
./target/debug/soulforge ir xcheck-1 --workspace /tmp/sf-xcheck
./target/debug/soulforge draft xcheck-1 --workspace /tmp/sf-xcheck
./target/debug/soulforge status xcheck-1 --json --workspace /tmp/sf-xcheck
./target/debug/soulforge events xcheck-1 --workspace /tmp/sf-xcheck

./target/debug/soulforge import xcheck-fail verification/fixtures/keyword_arg.py --workspace /tmp/sf-xcheck
./target/debug/soulforge analyze xcheck-fail --workspace /tmp/sf-xcheck
./target/debug/soulforge draft xcheck-fail --workspace /tmp/sf-xcheck   # exited 1 as expected
./target/debug/soulforge status xcheck-fail --json --workspace /tmp/sf-xcheck
./target/debug/soulforge events xcheck-fail --workspace /tmp/sf-xcheck

sha256sum verification/fixtures/keyword_arg.py verification/greeting.py
node /tmp/crosscheck_studio.cjs
```

- `cargo build --workspace --locked`: finished in `0.07s` (already built).
- `xcheck-fail draft`: exited `1` with stderr/stdout:
  ```text
  worker exited exit status: 1: line 6: wrong arguments
  ```
- `sha256sum`:
  - `verification/greeting.py`: `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5`
  - `verification/fixtures/keyword_arg.py`: `c98373559223cd4a3ab045600a3cad674511157093bdc5eae23189f5c62587ca`
- `node /tmp/crosscheck_studio.cjs`: `ALL_CROSSCHECK_ASSERTIONS_PASSED` (exit `0`).

## Comparison table — `xcheck-1` (`greeting.py`)

### Project status (`status xcheck-1 --json`)

| Field | Expected (CLI JSON) | Observed (Studio) | Match? |
| --- | --- | --- | --- |
| `id` | `xcheck-1` | `ID  xcheck-1` | Match |
| `state` | `drafted` | `State  drafted` | Match |
| `revision` | `5` | `Revision  5` | Match |
| `active_action` | `null` | `Active action  none` | Match |
| `last_error` | `null` | `Last error  none` | Match |
| `source.path / bytes / lines` | `source.py`, `105`, `7` | `Source  source.py (105 B, 7 lines)` | Match |
| `source.sha256` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | Match |
| `artifacts[0]` | `analysis`, `393`, `c2a1968e...ea59446` | `analysis (393 B)  c2a1968e53eb5dc576288d1181b31184080f2bae88e211464850ab919ea59446` | Match |
| `artifacts[1]` | `rust`, `212`, `66bbf497...e0ca960` | `rust (212 B)  66bbf497585cdb4ea48d4930b337697adb6c3fe13b46939eaebcce29fe0ca960` | Match |
| `artifacts[2]` | `cargo`, `98`, `11f5af78...25af8d` | `cargo (98 B)  11f5af78758227df6b17bda8dbdf31dbe530d93d82db7017ba1e80face25af8d` | Match |
| `artifacts[3]` | `contract`, `376`, `1b6b5bbf...6cd2f` | `contract (376 B)  1b6b5bbf16137c1c8af9fc7d9f1916c5a702a2f49e9f9596fc1cd1031ad6cd2f` | Match |
| `verification` | `null` | `Verification` / `  none` | Match |
| embedded `ir.symbols[0]` | `id=0, kind=FunctionDef, name=greet, line=1` | `[0,"FunctionDef","greet",1]` | Match |

### Standalone IR (`ir xcheck-1`)

| Field | Expected (CLI JSON) | Observed (Studio) | Match? |
| --- | --- | --- | --- |
| header | `["ID","Kind","Name","Line"]` | `["ID","Kind","Name","Line"]` | Match |
| `symbols[0]` | `id=0, kind=FunctionDef, name=greet, line=1` | `[0,"FunctionDef","greet",1]` | Match |
| `source.sha256` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | Match |

### Events (`events xcheck-1`)

| Seq | Expected `timestamp_ms` | Expected type / action / artifacts | Observed (Studio) | Match? |
| --- | --- | --- | --- | --- |
| 1 | `1797918667199` | `imported` | `#1  |  2026-12-22T05:51:07.199Z  |  imported` | Match |
| 2 | `1797918667200` | `started` / `analyze` | `#2  |  2026-12-22T05:51:07.200Z  |  started  |  analyze` | Match |
| 3 | `1797918667254` | `succeeded` / `analyze` / `analysis` | `#3  |  2026-12-22T05:51:07.254Z  |  succeeded  |  analyze  |  artifacts: analysis` | Match |
| 4 | `1797918667258` | `started` / `draft` | `#4  |  2026-12-22T05:51:07.258Z  |  started  |  draft` | Match |
| 5 | `1797918667311` | `succeeded` / `draft` / `rust, cargo, contract` | `#5  |  2026-12-22T05:51:07.311Z  |  succeeded  |  draft  |  artifacts: rust, cargo, contract` | Match |

- **Reversed events order:** Loading `[...events1].reverse()` still displayed `#1` first through `#5` in exact ascending order.
- **Timestamp `0` (`schemas/events.json`):** Rendered `"not recorded"` for all 3 events; no `1970` appeared.
- **Embedded IR suppression:** No `FunctionDef`, `greet`, or `symbols` dumped into the event timeline.

## Comparison table — `xcheck-fail` (`keyword_arg.py`)

| Check | Expected (CLI JSON) | Observed (Studio) | Match? |
| --- | --- | --- | --- |
| `id` | `xcheck-fail` | `ID  xcheck-fail` | Match |
| `state` (did not advance) | `analyzed` | `State  analyzed` | Match |
| `revision` | `5` | `Revision  5` | Match |
| `active_action` | `null` | `Active action  none` | Match |
| `last_error` | `worker exited exit status: 1: line 6: wrong arguments\n` | `Last error  worker exited exit status: 1: line 6: wrong arguments\n` | Match |
| `source.sha256` (unchanged) | `c98373559223cd4a3ab045600a3cad674511157093bdc5eae23189f5c62587ca` | `c98373559223cd4a3ab045600a3cad674511157093bdc5eae23189f5c62587ca` | Match |
| `artifacts[0]` | `analysis`, `395`, `9e8b851c...a21e1f` | `analysis (395 B)  9e8b851c475a76f8b12de32b59601307f17f835b37e05df9f1bb79c266a21e1f` | Match |
| `verification` (not verified) | `null` | `Verification` / `  none` | Match |
| `ir.symbols[0]` | `id=0, kind=FunctionDef, name=swap, line=1` | `[0,"FunctionDef","swap",1]` | Match |
| Event `#5` | `failed` / `draft` / `worker exited exit status: 1: line 6: wrong arguments\n` | `#5  |  2026-12-22T05:51:07.436Z  |  failed  |  draft  |  worker exited exit status: 1: line 6: wrong arguments\n` | Match |

## Stale display checks

- Valid `xcheck-1-status.json` (`pre.hidden=false`, `section.hidden=false`) followed by `[]`:
  - `STATUS: Choose a valid SoulForge job or report up to 16 MB.`
  - `PRE_HIDDEN: true`, `SECTION_HIDDEN: true`
- Valid `xcheck-1-status.json` (`pre.hidden=false`, `section.hidden=false`) followed by `{}`:
  - `STATUS: Choose a valid SoulForge job or report up to 16 MB.`
  - `PRE_HIDDEN: true`, `SECTION_HIDDEN: true`

## Mismatches & minor observations

- **Data mismatches:** None (all compared fields match between CLI JSON and Studio output).
- **Minor cosmetic note:** `last_error` and `failed` event `message` contain a trailing `\n` from Python stderr, leaving one extra blank line after the error line in Studio's `<pre>` output.
- **Known `source.lines` convention:** Both 6-line files (`greeting.py` and `keyword_arg.py`) report `lines: 7` in CLI JSON and Studio alike because `crates/core/src/project.rs` adds `+ 1` unconditionally after counting line breaks.

## Not verified in this task

- Live Docker verification (`verify --approve` / `export --approve`) — not part of Task 2.
- Visual browser rendering / screenshot — checked through the Node VM/DOM harness only.
- `verification/studio.cjs` was not edited (no missing coverage found for the core checks in this task).
- This is a local cross-check record, not a release approval.
