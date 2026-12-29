# Bounded multi-file string assembly (v0.2 development)

```text
soulforge bundle-string-plan ID --workspace WORKSPACE
soulforge bundle-assemble-strings ID --workspace WORKSPACE --approve --plan-sha256 SHA
soulforge bundle-string-status ID --workspace WORKSPACE
```

Use an already imported approved bundle of 2–8 flat UTF-8 Python modules. Helpers use `sf_` stems. The restricted grammar permits explicit local from-imports, positional string functions with one return, concatenation and entry main-guard prints. Unsupported syntax, external packages, dynamic behavior, cycles, aliases, unknowns and excessive output fail closed. The separate source-only candidate includes locked Cargo inputs, Rust modules and a static stdout prediction. Plan and status bind imported manifest and exact generated file bytes; changed approval, tampering and unexpected files are rejected.

No input program runs or builds during assembly; static prediction is not actual parity. No legacy job promotion. General module shapes, JSON/CSV/filesystem adapters, licensed fixture behavior and executable export remain open.

The static evaluator uses an explicit 64-level expression/call-depth cap, a 4096-node evaluation budget and an 8192-byte stdout cap. Deep acyclic chains and expanding strings are rejected before candidate reservation.

An opt-in, test-owned three-fixture regression compares Python and locked offline Cargo-built Rust stdout/exit results with the static prediction, including reordered arguments, nested calls, Unicode, and empty strings. It executes only original inert literals defined inside the test, never arbitrary imported user programs. Run:

```text
cargo test --offline --locked -p soulforge --test bundle_strings authored_string_bundles_match_actual_python_and_rust_output -- --ignored --exact
```

The regression normalizes Python CRLF to LF on Windows for this text-only trial. It is not general binary parity or acceptance of additional fixture categories.
