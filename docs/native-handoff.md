# Integrated native Verify/Export handoff (v0.1 development)

Use the same exact reviewed native greeting job throughout, in a trusted local workspace. At each approval, inspect the corresponding plan first and supply its actual digest; placeholders below are not approvals.

1. Prepare the [native source package](native-single-fixture.md).
2. `native-fixture-plan ID`, then `verify ID --approve --native-sha256 PLAN_SHA`. This explicit option selects the same locked native fixture runner as `verify-native-fixture`; normal Verify still uses the legacy worker.
3. `native-evidence-export-plan ID`, then `export-native-evidence ID --approve --manifest-sha256 HASH`.
4. `native-binary-export-plan ID`, then `export-native-binary ID --approve --plan-sha256 HASH`.
5. `native-repair-plan ID`, then `verify-native-repair ID --approve --plan-sha256 HASH`.
6. Supply the exact reviewed [calibrated RAM report](native-greeting-memory-2026-12-27.md): `native-handoff-plan ID --benchmark REPORT.json` returns the 35-file manifest. Review the source, executable, revision, receipts and recomputed benchmark medians. `export ID --approve --native-sha256 MANIFEST_SHA --benchmark REPORT.json` publishes the local directory under `artifacts/job-ID/native-handoff`.
7. `native-handoff-status ID` rechecks the exact output and original upstream evidence. Add `--workspace PATH` to any job command as needed.

The handoff contains the original 17 evidence-export files, 7 binary-run files including the ELF, 8 repair-run files including the raw diagnostic and derived receipt, 2 validated status reports and the exact calibrated benchmark JSON. The separate manifest is written last. The handoff does no source execution or Docker operation. It checks the originating job and receipts, exact binary/stdout agreement, file sets, bounded reads, digests and writer lock. Repeat export will not overwrite files. Interrupted output is not accepted and is retained for diagnosis. Trusted local writers and daemon are assumed.

The standard v1 project stays Drafted: legacy verification requires a different Python/Rust report and must not be fabricated from native-only receipts. The earlier full 20-pair original/native calibrated report is linked to this handoff by the exact source, executable, output, launcher and reported sandbox identities. The parser checks all 20 pairs, calibration, bounded values, exact reported sandbox settings and recomputed medians; neither consistency checking nor manifest approval independently attests measurement execution. Fresh process starts are not OS cold-cache starts, and RSS is not private bytes or tree memory. This is not a general differential runner or proof of release. The general worker/Studio protocol and version gate remain open.

## Prior 34-file checkpoint evidence, 2026-12-27

- Strict Clippy and formatting passed; 129 ordinary Debug and 129 ordinary Release tests passed, zero failures, six explicit opt-ins ignored per profile.
- Explicit project-owned pinned Docker fixture test passed through native Verify, evidence export, binary export, fixed two-attempt repair and native Export followed by status. The final manifest digest was `4e3fae8ef8ea316228f14a56821484e25d117cbfd81480e5472f2589f3bedfaf`; it is run-specific.
- 34/34 exported file sizes/hashes matched; missing approval, stale digest, held writer lock, missing predecessor, duplicate output, changed binary/source/diagnostic/manifest, extra file and changed upstream receipt refused. Legacy journal and `Drafted` state were unchanged.

## Current 35-file benchmark-linked checkpoint, 2026-12-27

- 131 ordinary Debug and 131 ordinary Release tests passed (zero failures, six ignored opt-ins each), formatting and strict Clippy passed.
- Explicit Release pinned local Docker integration of the exact chain passed, including the benchmark-linked final export. Manifest `d96b717a2436ca31cfd4865b6af0f5e6df5cf69162eb77b27c97f28e40e7cf0d` (run-specific), 35/35 file hashes and lengths matched.
- Rejected missing approval, stale digest, held writer lock, missing evidence, inconsistent reported benchmark median, duplicate export, changes to binary/source/diagnostic/benchmark/manifest, extra file, and changed upstream cleanup. Separate unit tests reject wrong fixture identity, sample output/order/calibration/median, launcher identity and sandbox/cleanup claims.
- Existing `Drafted` journal and source bytes unchanged. No original Python execution was repeated during final export. The archived calibrated 20-pair observations are consistency-checked and digest-bound, not independently re-attested by this test.
