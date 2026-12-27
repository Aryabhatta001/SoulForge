# Akshay core milestones through proposed V2.0

**Proposal, not yet accepted by the team.** Existing [roadmap](roadmap.md)
ends at V1.0 and its acceptance gates are authoritative. Development beyond
the current prerelease is incremental; neither a feature nor a test count
constitutes acceptance of a milestone. Do not create new tags or releases
without an explicit review decision. Teammates retain their assignments.

| Gate | Akshay-owned core work | Evidence needed |
| --- | --- | --- |
| V0.1 | Lock-aware native verification and export; behavior and provenance linked to immutable input; real baseline comparisons | Exact greeting already has source package and isolated fixed-output runners; general original/Rust pair, export, independent budget and behavioral evidence remain |
| V0.1.1 | OS-owned process tree stop, authenticated terminal evidence, bounded attempts, same-job recovery | Cancellation injected during worker startup, running, output publication and restart; proof of descendants and retained artifacts; no silent unlock |
| V0.1.2–0.2 | Actual bounded process-tree profiling, resource evidence stream, approved lesson storage and supported multifile adapter | Recorded same-machine samples, behavior equivalence and fixture rights; schema review with both consumers |
| V0.3–0.8.1 | Versioned adapter boundary, native JS/Node, desktop/UI, runtime observations, Java/C#, incremental C ABI, read-only supported hardware | Per-language fixture matrix and unknown handling; no unauthorized capture, driver modification or proprietary reconstruction |
| V0.9–1.0 | Installer, signed/digest-bound release artifacts, supported SDK, compatibility, recovery, security and resource gates | Clean install, reproducible artifacts, vulnerability disposition, independent end-to-end verification and signed-off support matrix |
| Proposed V1.1 | Stable plugin SDK and ABI compatibility, capability negotiation, explicit schema migrations | Backward-contract golden cases, migration rollback and clean upgrade |
| Proposed V1.2 | Durable scheduler for isolated worker processes; restart/cancel reconciliation; bounded CPU/memory/IO | Fault-injection matrix and concurrent owner isolation; recovery without losing verified evidence |
| Proposed V1.3 | Content-addressed artifact/evidence cache, reproducible build and benchmark pipelines | Cache invalidation by content/toolchain/config; corruption and cross-job leakage tests; real repeatable measurements |
| Proposed V1.4 | Generalized adapter execution/export orchestration with deny-by-default permissions and provenance | Independently licensed representative fixtures, unsupported capability reports; explicit approval and no silent fallback |
| Proposed V2.0 | Stable next-generation core API and artifact protocol, backwards-compatible migration, lifecycle, release packaging and interoperability | All agreed V1 gates closed, new contracts approved by Rust/Python/Studio consumers, clean cross-platform supported-matrix test and security review |

## Execution order

1. Finish the first unfinished V0.1 acceptance gate, not a version-number bump.
2. Close lifecycle, recovery and benchmark evidence before expanding runtime support.
3. Introduce adapters only against approved fixtures and agreed contracts.
4. Freeze, independently review and accept V1.0 before claiming post-V1 milestones.
5. Review the proposed V2 scope with Rudraraj and Rehan; record accepted contracts,
   fixture permissions, measurable criteria and a release decision per milestone.

Current checkpoint is the native single-job fixture path, described in
[native-single-fixture.md](native-single-fixture.md). Existing prerelease and
formal acceptance state are unchanged. Shared consumer approvals,
representative fixtures and release sign-off cannot be inferred from Akshay's
local work.

Current local V0.1 evidence: [integrated exact native handoff](native-handoff.md) and [calibrated exact 20-pair memory retest](native-greeting-memory-2026-12-27.md). These do not close generalized worker/Studio contracts, lifecycle and cold-cache profiling, or formal acceptance. The post-V1.0 lines above remain only proposed.
