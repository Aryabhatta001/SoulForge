# SoulForge daily TODO

Current focus: **Day 2 — Akshay's draft contracts**. Owners and current handles
are recorded in [MAINTAINERS.md](MAINTAINERS.md). Milestone gates remain in the
[roadmap](docs/roadmap.md); a finished daily task is not a release approval.

## Day 1 — Repository and foundation

- [x] Akshay: create the Cargo core/CLI workspace and local job workflow.
- [x] Akshay: create `Aryabhatta001/SoulForge` and push the initial source.
- [x] Akshay: run the greeting through live Docker verification and inspect the exported ZIP.
- [x] Akshay: publish `.env.example` with the optional Docker test setting.

## Day 2 — Draft contracts and ownership

- [x] Akshay: define acceptance criteria in [the Day 2 handover](docs/day-2.md).
- [x] Akshay: add typed Rust version 1 job and behavior contracts.
- [x] Akshay: validate job manifests in the Rust CLI without Python.
- [x] Akshay: add `validate --kind behavior`, a behavior JSON Schema and a greeting example.
- [x] Akshay: add shared job cases for Rust/Python compatibility and contract rejection tests.
- [x] Akshay: record maintainers and code ownership using Rudraraj's current handle, `@Rudrarajsinh-Rana`.
- [x] Akshay: record Rehan's handle, `@Rehan-503`, and assign Studio, verification and shared review ownership.
- [x] Akshay: pass formatting, Clippy, Rust, Python and Studio checks, including the live Docker pipeline test.
- [x] Akshay: review the implementation, README and Day 2 handover before publication.
- [ ] Handover: Rudraraj reviews the draft job/behavior contracts for Python compatibility.
- [ ] Handover: Rehan (@Rehan-503) reviews the draft behavior example with Studio.

## Day 3 — Next proposed core work

- [ ] Akshay: draft project and intermediate-representation types after contract review.
- [ ] Akshay: define immutable input references and job/artifact relationships.
- [ ] Akshay: add state transition and persistence acceptance criteria before implementation.

## Teammate queue

- [ ] Rudraraj: add a supported string-function fixture and an unsupported-input case, with pipeline tests.
- [ ] Rehan: check the expected greeting output in Studio and add a fixture-based viewer check.
- [ ] Akshay: select a repository license and record the release decision after independent review.

The dated `handoffs/` bundle remains a historical snapshot. Develop against the
repository root and use the current maintainer and TODO files for handover.
