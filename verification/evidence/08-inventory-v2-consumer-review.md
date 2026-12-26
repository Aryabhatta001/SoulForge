# Inventory v2 Consumer Review (Draft)

- **Date:** 2026-12-23
- **Commit:** `6669b0b` (`main`)
- **Author:** Rehan (draft)
- **Reviewer:** pending
- **Reviewed files:** `intelligence/proposals/inventory-v2.example.json`, `studio/index.html`, `docs/akshay-core-review-2026-12-22.md`

## 1. What `studio/index.html` does with `inventory-v2.example.json`

Based on static inspection of `studio/index.html` (no browser was launched):

- **Result: Rejects it** with the standard invalid-file message (`"Choose a valid SoulForge job or report up to 16 MB."`).
- **Exact dispatch trace in `studio/index.html`:**
  1. `Array.isArray(data)` (`studio/index.html:223`): false (object).
  2. `data.kind === "worker_outcome_inspection"` (`studio/index.html:241`): false (no `kind` field).
  3. `data.operation` (`studio/index.html:290`): false (no `operation` field).
  4. `Object.hasOwn(data, "language") && Object.hasOwn(data, "job_id")` (`studio/index.html:291`): false (has `job_id`, no `language`).
  5. `Object.hasOwn(data, "state") && Object.hasOwn(data, "revision")` (`studio/index.html:297`): false.
  6. `digest(data.source_sha256) && digest(data.rust_sha256)` (`studio/index.html:325`): false.
  7. Falls through to v1 analysis branch (`studio/index.html:348-349`): `job` is `undefined`, `jobInfo(undefined)` throws, caught at `studio/index.html:358-359` → sets status to `"Choose a valid SoulForge job or report up to 16 MB."`.
- **Action for Rehan:** Real browser status message is **not yet checked** (VM harness confirmed `"Choose a valid SoulForge job or report up to 16 MB."`). Load `intelligence/proposals/inventory-v2.example.json` in a browser and paste the exact status message here.

## 1a. Provisional `inventory_v2_inspection` wrapper in Studio (2026-12-25)

- Akshay added the provisional `inventory_v2_inspection` wrapper (`crates/core/src/store/inventory_v2.rs:286–294, 319–327`; `docs/inventory-v2-inspection.md`).
- `studio/index.html` now displays that wrapper read-only under a visible banner:
  `"PROVISIONAL: inventory v2 contract not approved; authority: none"`
- Displayed fields: `job_id`, committed `revision`, `inventory_sha256`, `source` `sha256`, `analyzer_python_version`, `symbols` (`ID`, `Kind`, `Qualified Name`, `Line`), `entry_points`, `cli_arguments` (`null` shown as `unknown`), advisory `imports`/`dynamic_imports`, `side_effects` as `WARNING`, and `unknowns` as `UNKNOWN` with line and reason. No action buttons.
- Raw `inventory-v2.example.json` is still rejected with the standard invalid-file message. v1 IR and v1 analysis remain unchanged.

## 2. Draft field-by-field consumer decisions

> **DRAFT, Rehan has not confirmed.** These lines are proposed defaults aligned with `docs/akshay-core-review-2026-12-22.md` for Rehan to review, edit, or replace before finalizing.

| Field | Draft proposal |
| --- | --- |
| `version` | proposed: accept, require explicit `"2"` and keep v1 and v2 readers strictly separate so mixed schemas fail. |
| `job_id` | proposed: accept, require valid job ID matching the open project (never a path). |
| `sha256` | proposed: accept, require 64 lowercase hex digest matching the imported raw source bytes. |
| `analyzer_python_version` | proposed: accept, display as producer metadata only and never as proof of runtime compatibility. |
| `symbols` | proposed: accept-with-condition, require unique IDs, known kinds, in-range positive lines, and valid `parent_id` links before rendering. |
| `entry_points` | proposed: accept, display as static observations with line numbers (not runnable command claims). |
| `cli_arguments` | proposed: accept, display constant values and show `null` explicitly as unknown rather than absent or `false`. |
| `imports` | proposed: accept-with-condition, display advisory classification (`stdlib`/`relative`/`third_party`/`unresolved`) without implying resolution or installation. |
| `dynamic_imports` | proposed: accept, display literal target or unknown (`null`) as a review flag with line number. |
| `side_effects` | proposed: accept, display as warning metadata (`category`, `api`, `line`), never as permission or runtime proof. |
| `unknowns` | proposed: accept, render every unknown prominently with its line and reason so blockers are never hidden. |

## 3. Open question: canonical wrapper naming

Three different job/hash wrapper shapes currently exist across the formats:

- **v1 analysis (`schemas/analysis.json`):** `job` (full manifest object) + top-level `sha256`
- **Inventory IR (`schemas/ir.json`):** `job_id` (string) + nested `source.sha256`
- **Inventory v2 (`intelligence/proposals/inventory-v2.example.json`):** `job_id` (string) + top-level `sha256`

**Question for Akshay and Rudraraj:** Which wrapper shape is canonical going forward so Rust, Python, and Studio do not have to maintain three incompatible dispatch shapes?

## 4. Real-browser load result (2026-12-26, independent run)

- **Commit:** `fbda45e714aa9aa42ca605eeabc4335d87714c63` (branch `rehan/soulforge-pdf-roadmap-execution`, clean tree)
- **Environment:** Linux x86_64, headless Firefox (fresh profile, `--no-remote`), `studio/index.html` loaded unmodified via a throwaway harness in `/tmp` that attaches the file to the real `<input type="file">` and fires `change`, so the real `select.onchange` handler runs.
- **Input:** `intelligence/proposals/inventory-v2.example.json`, SHA-256 `1876f4a20391cbfef7be2deb5aa480e9555b6ef467e05bc66df6dcbde25a7745`.
- **Observed status line (screenshot):** `Choose a valid SoulForge job or report up to 16 MB.`
- **Conclusion:** the raw example is rejected as a whole by the real browser consumer, matching the VM harness and the static trace in section 1. Section 2 remains a draft; the 11 field decisions and the canonical wrapper (section 3) still need confirmation from Rehan, Akshay and Rudraraj. This section does not approve inventory v2.
- Only the first case in the harness was captured in the screenshot. Per-case browser results for the wrapped fixtures are not recorded here; those are covered by `node verification/studio.cjs` (passed on this commit).
