# Bounded multifile source bundles (V0.2 foundation)

`bundle-import MANIFEST SOURCE_ROOT --workspace WORKSPACE --manifest-sha256 HASH --approve`
copies **only** explicitly named UTF-8 Python files from a reviewed v1 manifest
into a separate `workspace/bundles/bundle-ID` namespace. It checks exact
manifest bytes, each file length and SHA-256, 1–32 sorted unique safe relative
path labels (up to 8 components), no reparse directories or files, 128 KiB
per-file and 2 MiB total. No source-root scan, imports, analysis, Python,
package lookup or arbitrary execution occurs. Existing destinations are
reserved once and never overwritten; a final receipt commits the imported
snapshot. Partial output is retained but never reported as complete.

`bundle-status ID --workspace WORKSPACE` rechecks manifest, receipt and all
declared copied bytes, rejecting missing/extra entries in listed source
directories. `bundle-graph ID GRAPH --workspace WORKSPACE` additionally
checks every graph path/hash and entry path against that copied snapshot. It
does not prove that declared imports, symbols, or behavior are correct.

The separate bundle schema is intentionally not a v1 single-file job or a
worker contract. Current producer and Studio are not assumed to consume it.
No native multi-file execution, behavior approval, dependency resolution or
v1 job event transition is implied. The small test sources in
`schemas/fixtures/bundle-greeting/` are authored synthetic fixtures for the
core import/graph checks, not a licensed third-party application or completed
V0.2 fixture set. Actual five-fixture acceptance and worker/Studio agreement
remain separate.

## Exact native multi-file greeting assembly

The separately authored two-file greeting has a fixed manifest, graph and
AppSpec sample (`schemas/bundle-greeting-*.json`). After importing the exact
manifest, review the graph and fixed AppSpec. Only this known fixture can
be assembled; `bundle-assemble-greeting greeting GRAPH SPEC --workspace
WORKSPACE --manifest-sha256 M --graph-sha256 G --spec-sha256 S --approve`
requires all three exact approved hashes and checks the copied source and
logical module plan. The candidate is reserved in the bundle's
`candidate/` with its start record. It writes a fixed 2-module Rust
source structure, zero-dependency Cargo manifest and lock, exact reviewed
graph/spec, and declared expected stdout. A final receipt marks
`assembled_unverified`. `bundle-candidate-status` rechecks start and
receipt identities and actual bytes, including the lock. Existing output
cannot be overwritten; interruptions are not auto retried or promoted.

This is a separate bundle state, not v1 job Draft/Verified, and does not run
Cargo, Python, the Rust source or Docker. The declared behavior is not verified.
Actual supported multi-file reconstruction, producer/Studio integration,
general locked runner and export require team-reviewed scope and independent fixtures.
The separate [fixture-only runner](native-fixture-runner.md) builds and checks
this exact fixture against fixed stdout without changing bundle or v1 job state.
