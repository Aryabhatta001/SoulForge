# 0001  Separate the CLI from workspace operations

Proposed on 2026-12-14. Maintained by Akshay.

Studio and the CLI will share filesystem behavior. Keep argument parsing and
exit codes in crates/cli and directory creation in crates/core. Use a single
Cargo lockfile to reproduce dependency versions.

A new workspace reserves its root before creating projects and artifacts.
Refusing existing roots avoids adopting unrelated files. If setup fails,
cleanup only attempts to remove empty directories created by this invocation.
A crash may leave a partial root. Inspect it before choosing a fresh path.

## Verification

The CLI tests check that repeating init preserves existing project files and
that a missing parent causes an error. Akshay owns the remaining foundation
checks in the [roadmap](../roadmap.md).
