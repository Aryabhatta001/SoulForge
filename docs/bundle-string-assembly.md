# Bounded multi-file string assembly (v0.2 development)

```text
soulforge bundle-string-plan ID --workspace WORKSPACE
soulforge bundle-assemble-strings ID --workspace WORKSPACE --approve --plan-sha256 SHA
soulforge bundle-string-status ID --workspace WORKSPACE
```

Use an already imported approved bundle of 2–8 flat UTF-8 Python modules. Helpers use `sf_` stems. The restricted grammar permits explicit local from-imports, positional string functions with one return, concatenation and entry main-guard prints. Unsupported syntax, external packages, dynamic behavior, cycles, aliases, unknowns and excessive output fail closed. The separate source-only candidate includes locked Cargo inputs, Rust modules and a static stdout prediction. Plan and status bind imported manifest and exact generated file bytes; changed approval, tampering and unexpected files are rejected.

No input program runs or builds during assembly; static prediction is not actual parity. No legacy job promotion. General module shapes, JSON/CSV/filesystem adapters, licensed fixture behavior and executable export remain open.
