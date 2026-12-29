# Akshay v0.1.1-v0.2 core review candidate — 27 December 2026

Base: 648f4dde7296058429210115a031a112299087af (Rudraraj acceptance-packet evidence already preserved on main). The candidate is isolated from the existing dirty working checkout and contains four milestone-specific core commits:

- c28b976: retained Windows Job Object accounting and cancellation observations (v0.1.1).
- 4083ba1: validated signed resource pair inspection (v0.1.2).
- ca01b38: evidence-bound local lesson acknowledgement (v0.1.3).
- 1d3f42f: bounded multi-file string assembly, evaluation-depth and expansion refusal, and authored fixture parity (v0.2).

## Local Windows verification (exact combined core snapshot)

- Cargo formatting check and strict Clippy all targets (locked/offline): PASS.
- Serial locked offline Rust workspace: 143 ordinary Debug and 143 ordinary Release tests passed, zero failures, ten ignored opt-in tests per profile. The opt-in authored string-bundle test and the actual contained cancellation test were run separately as listed below.
- Authored multi-file string-bundle parity: three fixture programs compared with real Python 3.13.17 and locked offline Cargo-built Rust; Debug and Release CLI test invocations both passed (one test/three distinct fixtures each). Exact expected and static-predicted text stdout (Python CRLF normalized on Windows), successful exit, empty stderr, and post-build candidate integrity matched. The fixtures cover multi-module argument order/Unicode, nested calls/brace literals, and independent helpers/empty strings. Acyclic depth overflow and excess expansion fail before candidate reservation. This is scoped evidence for the bounded string subset only.
- Explicit Release actual contained CLI cancellation fixture: 1/1 passed in 5.70 s after supplying the required exact native Python 3.13 interpreter. Initial invocation lacked the interpreter environment variable and stopped before execution; the corrected run passed. Direct reap observation persisted; multi-member tree-empty observation remains false, unfinished journal and partial artifact retained and new fresh import created.
- Locked offline Debug workspace build passed. Python 3.13.17 standalone 28/28 suites, CLI 9/9 executed tests (one Docker skip), and Studio static tests (including 32 job manifests) passed. Docker-specific and Windows live Studio harnesses were not run in this checkpoint; no claims about hosted CI or CodeQL results yet.
- Changed Markdown relative links and git diff whitespace checks passed.

## Scope and acceptance

No CodeRabbit configuration, CI workflow, branch rule, dependency, Python analyzer, Studio implementation or shared schema changes. The original candidate's governance changes were deliberately excluded. Human review and CodeQL/CI remain required on the exact PR head. The four commits are separate review units; combined final-snapshot checks above do not claim separate intermediate-commit test runs.

Open: independent authenticated whole-tree termination and residual reconciliation, approved same-job resume, negotiated shared contracts, reproducible real matched process-tree measures, actual independently approved lesson reuse and retention/deletion, and broader licensed multi-file fixture categories (config/JSON/CSV/filesystem adapters and independent behavior evidence). Formal v0.1, v0.1.1, v0.1.2, v0.1.3 and v0.2 acceptance HOLD. No stable release/tag or merge is claimed.
