# Gate 4 RC verification record — Rudraraj (`@Rudrarajsinh-Rana`)

- **Date:** 2026-12-27
- **Frozen commit checked:** `648f4dde7296058429210115a031a112299087af` (`main`, clean working tree)
- **Host:** Windows, `Python 3.13.17`, Docker Desktop (`python:3.13-slim`, `rust:1.90-slim`)
- **Disposition:** **HOLD** pending Rudraraj's explicit authorship/Apache 2.0 confirmation and Gate 5 joint sign-off (Akshay + Rehan + Rudraraj).

## Full Gate 4 checks run on `648f4dd`

| Check | Exit | Result |
| --- | --- | --- |
| `cargo fmt --all --check` | `0` | Passed (no output) |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | `0` | Passed (`13.96s`) |
| `cargo test --workspace --locked` | `0` | **135 passed**, 0 failed, 9 ignored (explicit opt-in / Docker / contained-worker tests) |
| `node verification/studio.cjs` | `0` | Passed (all 19 Studio view/contract checks incl. 32 job manifests, experience ledger, module graph, adapter registry) |
| `py -3.13 -I verification/run_python_checks.py` | `0` | **28/28 standalone Python suites passed** (`12.29s`) |
| Live Docker `test_pipeline.py` (`SOULFORGE_CONTAINER_TEST=1`) | `0` | **13/13 passed**, 0 skipped (`2.483s`) |
| Live Docker `test_cli.py` (`SOULFORGE_CONTAINER_TEST=1`) | `0` | **10/10 passed**, 0 skipped (`8.876s`) |
| Live Gate 2 `greeting.py` end-to-end (`init` → `export`) | `0` | `state: "exported"`, `revision: 9`, `verified.zip` `1900` bytes (`checksums_ok: True`, `python_container_ms: 953.37`, `rust_build_and_run_container_ms: 1459.05`) |

## Calibrated RAM / startup benchmark reference

Per `docs/native-greeting-memory-2026-12-27.md` (referenced in `v0.1.md`, 20 alternating sample pairs):
- Median launch-to-exit: **11.957 ms** Python vs **0.907 ms** Rust (`13.18x` ratio).
- Median child peak RSS: **9,056 KiB** Python vs **1,996 KiB** Rust (`77.96%` lower).

## Fixture licensing status (pending explicit confirmation)

- `verification/fixtures/swap_args.py` (`ed1669d6d7bf788ccc610547a6a9d51643a7c214935e84a9494cb21d83d4b76c`) — **pending `@Rudrarajsinh-Rana` confirmation**
- `verification/fixtures/keyword_arg.py` (`c98373559223cd4a3ab045600a3cad674511157093bdc5eae23189f5c62587ca`) — **pending `@Rudrarajsinh-Rana` confirmation**
- `intelligence/proposals/inventory-v2.example.json` (`1876f4a20391cbfef7be2deb5aa480e9555b6ef467e05bc66df6dcbde25a7745`) — **pending `@Rudrarajsinh-Rana` confirmation**
