# Digest-approved differential CLI Verify/Export (development)

This is a generalized Rust-owned verification path for the existing supported single-file Python string-program translator, not arbitrary program reconstruction. It accepts an existing tracked Drafted job whose immutable source, Rust draft, behavior contract and exact legacy translator Cargo manifest agree. It rejects native greeting-marked drafts, extra draft files, unsupported dependencies, source >16 KiB, Rust >128 KiB and expected stdout >8 KiB. It does not change existing Verify/Export behavior or mark the legacy v1 job Verified/Exported.

## Workflow

Use the existing import/analyze/draft workflow. Review original source, generated Rust and expected behavior. Only authorize source you are permitted to execute.

```text
soulforge differential-plan JOB
soulforge verify JOB --approve --differential-sha256 PLAN_SHA
soulforge differential-status JOB
soulforge differential-export-plan JOB
soulforge export JOB --approve --differential-sha256 MANIFEST_SHA
soulforge differential-export-status JOB
```

The plan digest binds the job ID/revision, source/analysis/Cargo/contract/generated Rust, synthesized zero-dependency Cargo.lock, expected stdout, fixed Python/Rust image IDs and command identities. Inspect the plan and use the exact returned digest; a placeholder is not approval. Use `--workspace PATH` if needed.

The explicit differential approval runs original Python and generated Rust sequentially in separate pinned cached Linux Docker containers on the same local daemon. Bytes are streamed, hashed, and never used as shell syntax or host executable. Images cannot be pulled. Fixed commands, non-root, read-only root, no network, no mounts, no extra capabilities, bounded CPU/RAM/PIDs/tmpfs, deadlines and capped stdout/stderr are inspected. Cargo uses offline/locked/frozen and a generated fixed zero-dependency lock. The actual original and Rust stdout must both exactly equal the reviewed contract, stderr must be empty and exit zero. Rust executable bytes must match a Linux x86-64 ELF hash emitted by the build. No host execution. The writer is held throughout; a changed plan, missing image, mismatch, uncertain termination or output/capture failure cannot publish success.

The runner retains its plan, independently inspected phase sandbox/terminal/cleanup evidence, stdout and artifact receipt. It removes only the explicitly owned terminal containers after identity checks. If container ownership or shutdown is uncertain, output remains incomplete; do not manually remove locks while a writer is active. If a pre-start identity/plan check fails a created but unstarted container may remain for diagnosis. The final result is written last. Status reconstructs the report and verifies exact file layouts and contents against the current job.

The separately reviewed export copies the seven input/lock files, two phase records and receipts, both observed stdout streams and executable, including an artifact identity receipt, into a single local directory with a manifest written last. No Docker run during export. It refuses overwrite, held writer lock, stale approval, reparse/extra files and altered upstream evidence. It remains a trusted-local evidence mechanism, not cryptographic attestation against hostile workspace/daemon owners, signing or release.

The legacy worker report and Studio convention are not silently changed; discovery and producer/consumer agreement plus independent teammate verification remain required for formal v0.1 acceptance. This narrow exact-output protocol is not general semantics or resource measurement.

## Local positive evidence, 27 December 2026

The opt-in Release CLI integration exercised two newly authored inert fixtures through the actual Python 3.13 static Analyze/Draft worker, then approved differential Verify and Export. Both original and generated Rust were executed inside their respective pinned isolated containers. Both 23-file exports passed exact hash/length reinspection. No original user program or third-party source was reused.

| Job | Observable stdout | Rust ELF bytes | Export manifest SHA-256 |
| --- | --- | ---: | --- |
| wordpair | Alpha Beta (newline) | 4,008,256 | d74b44a1aea6b3d261ba0aae6d946bc7cc924d075590c41f47deb830455e29c5 |
| compose | right :: left (newline), 第二行 (newline) | 4,011,440 | 10d99a1a4dfa6929028f419de0d7a3976d82edbfb50d6513419feb4e68adbedb |

Runnable ELF SHA-256: wordpair `ec18ee62e6beb25d11e8628ae7cf13704c68d15ccd00e1c4c97deb2139df7220`; compose `d86d698902dd0878c9d43f5475d74287fa1dc504d1cd20840b5eb516adb501b6`. These are observations, not shipped executables. Both source bytes and legacy Drafted journals were unchanged. Four exact owned container IDs were independently confirmed absent after the run. Missing approval, stale digest, held lock, duplicate export, changed original cleanup, changed exported executable/receipt/stdout/source/manifest were refused.

The original positive integration command used the documented opt-in Rust test and explicit portable native Python 3.13.17 only for static worker generation. The actual programs ran in pinned containers, never in the host interpreter. The test is not an independent release review.

Final ordinary checks: formatting, strict Clippy, 132 Debug + 132 Release, zero failures and eight opt-ins ignored per profile (includes the two explicit differential tests). An initial parallel repeat was interrupted by Windows error 1450 (insufficient resources); both full serial reruns passed. The positive opt-in passed as above. The separate Release mismatch opt-in passed (1 test, 8.32 s): both wrong-original and wrong-rust outputs were refused without publishing a successful result or export. Docker was idle after the run.
