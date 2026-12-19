# Developing SoulForge

Use the [team assignments](docs/roadmap.md#team-assignments) to find the owner
for a change. Each developer tests their own component. For changes to shared
JSON formats, involve the owners of the consumers before merging.

For each change, pick a task from the [roadmap](docs/roadmap.md), define its
acceptance criteria and add a regression test. Keep CLI arguments and output
in crates/cli and reusable workspace operations in crates/core.

Run these checks from the repository root before merging.

For contract changes, run both Rust and Python suites: they consume the shared
job cases in `verification/fixtures/job-manifests.json`. Keep the behavior
example in `schemas/contract.json` consistent with the greeting translator.
See [Day 2 contract notes](docs/day-2.md) and [current maintainers](MAINTAINERS.md).

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
py -3.13 -I verification/test_worker.py
py -3.13 -I verification/test_pipeline.py
cargo build --workspace --locked
py -3.13 -I verification/test_cli.py
node verification/studio.cjs
```

The native lifecycle suite requires the built CLI. Set `SOULFORGE_CONTAINER_TEST=1`
to include live Docker verification/export in both Python pipeline and CLI suites.
For storage changes, include restart, failure, concurrent writer and changed-input
regressions. See the [Days 3-7 interfaces](docs/days-3-7.md) for journal boundaries.

For interface changes, update the versioned examples and test each consumer.
For security changes, document the trust boundary and test failure paths.
Before a release, repeat the checks from a clean source copy, record limitations
and rollback steps, and have Akshay record the release decision.
