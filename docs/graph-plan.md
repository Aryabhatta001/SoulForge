# Logical module graph and locked dependency planning (V0.2 / V0.2.2)

`soulforge graph-plan schemas/module-graph.json` reads a deliberately
synthetic bounded v1 module graph. The supplied lower-case logical names,
relative Python path labels, source hashes and declared import edges are
checked for duplicates and references. Deterministic dependency-first order
is emitted only for an acyclic graph; cycles and unknown dynamic imports
remain explicitly unresolved. No source files are opened or copied.

Dependencies require exact three-component versions, hashes and license
labels. The proposed caller-supplied allowlist is compared across all four
fields; a different version/hash/license is unmatched, never silently
resolved, substituted, installed or fetched. A matching label is not legal
approval or package provenance. The existing native greeting assembly alone
uses a real zero-dependency Cargo.lock. Multi-file source snapshots,
package/relative import semantics, actual dependency resolver and
substitution verification require Rudra's evidence, source rights and
Rehan's five fixtures and independent checks.

`soulforge adapter-registry` supplies a versioned static capability view:
only the narrow single-source Python CLI preview with native greeting
assembly is implemented; logical multi-file/dependency planning is
plan-only; Node, desktop, trace, binary/hybrid, Java/C#, FFI and hardware
remain unsupported. This seeds the future SDK registry, not the SDK or
stable release. No process, driver, firmware, network, application or
dependency activity occurs.

The separate bundle-graph command now binds logical graph identities to copied bounded source bytes via the bundle receipt. This does not attest import semantics or third-party provenance. The exact two-module greeting can be assembled into unverified native source; no general Python multi-file runtime is claimed.

### Optional declared import-edge inspection (core producer)

`graph-plan GRAPH --include-edges` returns an opt-in `graph_edges_inspection`
envelope (`version: "1"`, `authority: "none"`, original `plan`, and sorted
`import_edges` rows containing `importer` and `imported`). Both DAG and cyclic
graphs retain their validated declared edges. The same strict input validation
applies; unknown or duplicate edges reject the whole graph. Default v1 output
and bundle graph behavior remain unchanged. This is only a logical graph, not
import resolution, source reading or execution proof. Rehan's Studio consumer
for the new envelope is separate pending integration.
