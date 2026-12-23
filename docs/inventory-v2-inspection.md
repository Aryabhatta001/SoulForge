# Draft inventory-v2 Rust inspection (Akshay scope, local only)

Base: combined GitHub main `652b49cc7c22a8d8064c26ea1c60188a57f92b1a`. No release or agreement is recorded.

## Use

After native import and successful v1 analysis, ask the Python worker to create its own static inventory. Then inspect the fixed local inventory file without running Python again:

```text
soulforge inspect-inventory-v2 demo --workspace workspace
```

The command opens an already tracked job and reads only `artifacts/job-demo/inventory.json`. The report is a separate `inventory_v2_inspection` wrapper, version 1; nested inventory must be version 2. The existing v1 IR and job/manifest/analysis schema are not changed. The output contains the exact inventory SHA-256 and current committed revision, plus the typed static observations; `authority` is always `none`. No import, generation, worker invocation, execution, approval, promotion, or journal writes occur. No claim is made that producer assertions are true.

## Provisional consumer decisions

- Require the exact eleven v2 top-level fields; reject mixed/extra nested schemas and missing explicit nullable fields. Bind job ID and raw-source SHA-256 to the existing journal and verify committed source/artifact integrity. Reject missing inventory, observed writer lock, unfinished action, pre-analysis state, changed observed snapshot or non-regular file. This assumes the project's existing trusted workspace model; inspection is not atomic and a matching hash alone is not proof of producer authenticity.
- Require ordered, positive and in-range line locations (same line-count convention as v1 SourceSnapshot); contiguous unique symbol IDs; parent must precede child and be a class/function scope. Duplicate qualified names may legitimately occur; top-level class/function names are direct; nested class/function names follow the parent path. Preserve producer's current unqualified import names even inside a scope. Cannot validate column tie-break, AST truth or exact lexical nesting without another independent analyzer.
- Analyzer version is only bounded dotted numeric metadata. Entry point kind/API and dynamic import API are presently the known producer spellings; classification and side-effect category are typed advisory labels, never permission or runtime proof. The consumer does not recalculate stdlib membership or the producer side-effect allowlist.
- CLI constants are scalar JSON/null; nullable type/help/required and dynamic target are explicit null when unknown/absent. Empty flags and string metadata are allowed because the producer can emit empty values and currently omits unknowns for some unresolved fields. Non-JSON numeric extremes (e.g. Python float infinity) fail closed. Current producer also resolves import aliases despite the older proposal's no-alias limitation. These are provisional compatibility observations, not shared schema agreement.
- Bound report size to 16,000,000 bytes, combined rows 100,000, text fields 65,536 UTF-8 bytes and individual list lengths 4,096, in addition to the existing source-size limit. Oversized otherwise-valid draft reports are unsupported. No source execution or dependency installation is needed.
- Rehan's Studio v2 viewer and Rudra's producer remain unchanged. The consumer report intentionally does not masquerade as a v1 Studio artifact. Canonical wrapper, exact nullable/unknown semantics, independent producer review, additional fixtures, and final integration/release gates remain open.

## Local verification, 23 Dec 2026

- Locked offline Rust full workspace: Debug 82/82 and Release 82/82 passed, including 3 new tests (strict identity/schema/nullable fields, no journal or v1 state mutation, proposal/example and nested import conventions). Formatting, Clippy all targets with warnings denied, debug build and diff check passed.
- Actual Python 3.13.14 worker static greeting inventory accepted by native CLI both at analyzed revision 3 and drafted revision 5. The 568-byte producer report SHA-256 is `221fe4a97d2881fc0827b54241b69016e411cf119323c308426222c970b66f1f`. Comparing exact SHA-256 of all workspace files before/after each read showed 7/7 and 12/12 unchanged. No imported or generated app executed for this v2 check.
- Existing local Python 3.13.14 complete runner 21/21 standalone suites and CLI 10/10 passed with existing cached Docker greeting checks enabled; Studio existing Node harness passed. This does not add Studio v2 support or prove hosted CI.
- No commit, push, release, external source execution or teammate edits. Independent review and agreement remain open.
