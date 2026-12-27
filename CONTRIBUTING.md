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
cargo test --workspace --locked --release
cargo build --workspace --locked
py -3.13 -I verification/run_python_checks.py
py -3.13 -I verification/test_cli.py
node verification/studio.cjs
```

The native lifecycle suite requires the built CLI. Set `SOULFORGE_CONTAINER_TEST=1`
to include live Docker verification/export in eligible standalone Python suites and the CLI suite. The full runner is used in both CI jobs.
For changes to static worker or native fixture handling, include the explicit approved existing fixture regressions described in [static retry](docs/static-retry-2026-12-23.md), [worker capture](docs/worker-capture-2026-12-23.md), [static deadline](docs/static-deadline-2026-12-23.md) and [native fixture runner](docs/native-fixture-runner.md); the deadline test takes over 60 seconds.
For storage changes, include restart, failure, concurrent writer and changed-input
regressions. See the [Days 3-7 interfaces](docs/days-3-7.md) for journal boundaries.

For interface changes, update the versioned examples and test each consumer.
For security changes, document the trust boundary and test failure paths.
Before a release, repeat the checks from a clean source copy, record limitations
and rollback steps, and have Akshay record the release decision.


## Pull-request-only contribution policy

All changes to source, tests, documentation, CI, schemas, and repository-controlled settings (including CodeRabbit) must be made on a working branch and submitted through a pull request targeting main. Never push directly to main, force-push main, bypass review, or publish a stable release from an unreviewed commit.

1. Synchronize with main and create a short-lived branch.
2. Make a focused change, update the related Markdown documents, and run the local checks above.
3. Open a pull request using the repository template. Include test evidence, scope, risk, and known limitations.
4. Wait for both Windows and isolated GitHub Actions checks and a CodeRabbit review on the exact current PR head. Resolve findings or record evidence-based dispositions. CodeRabbit does not replace human review.
5. Require independent human maintainer approval; for shared formats, consult each affected owner. Merge through GitHub only after checks and approval. No bot auto-approval or auto-merge.

Repository settings that cannot be stored in Git (for example, GitHub rulesets or CodeRabbit service billing/permissions) require a documented proposal through a PR and an authorized repository administrator applying the reviewed change separately. Do not claim GitHub branch protection is active unless the live repository ruleset is verified.
