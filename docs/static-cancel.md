# Static cancellation request (v0.1.1 development)

The existing opt-in Windows contained Analyze/Draft supervisor now supports an explicit cooperative cancellation request. It is not the legacy uncontained worker, Verify/Export, a background service, or arbitrary process cancellation.

For a contained run already started in a separate terminal, use the same workspace:

```text
soulforge static-cancel-plan JOB --workspace WORKSPACE
soulforge cancel-static JOB --workspace WORKSPACE --approve --request-sha256 APPROVAL_SHA
soulforge static-cancel-plan JOB --workspace WORKSPACE
soulforge recovery-plan JOB --workspace WORKSPACE
```

The digest binds the canonical job journal root, committed start event (job, revision, timestamp and action) and immutable source hash. The plan exposes only digest and local observations, not the canonical filesystem path. Request creation requires the current tracked static action, observed writer lock and supervisor readiness marker. Duplicate requests are idempotent. Empty exclusive marker directories distinguish readiness, request and owning supervisor acknowledgement; malformed markers fail closed. A readiness/lock observation is not proof that a process is alive. A simultaneous completion may win; request creation is not a cancellation result.

Only the contained supervisor polls and acknowledges the exact request, then requests termination of its anonymous Windows Job Object via the existing kill-on-close guard and reaps its directly owned child. It checks the request before releasing the launch gate, during output polling and before returning completed output. No PID scanning, job adoption, external kill command or lock removal by the requestor. The diagnostic withholds output and preserves the unfinished journal. The acknowledgement neither guarantees tree quiescence nor authorizes same-job retry/resume. Do not delete locks or residual artifacts. If unlocked, the existing explicitly reviewed fresh-source recovery can create a separate job without reusing residual output; it does not prove historical tree termination.

## Local test evidence
The real Windows owned inert helper/leaf regression passed: the leaf reached its ready marker, the supervisor accepted and acknowledged the exact request, its directly owned helper was reaped, the leaf's delayed completion marker never appeared, no old journal event or state was promoted, and fresh recovery produced a separate imported job. The distinct real CLI regression passed across two workspaces with the same job ID and source, including absent approval, cross-workspace digest denial, acknowledgement and corrupted-marker denial. Formatting and strict Clippy passed. A full serial Debug workspace pass completed with 135 passed, zero failures and eight ignored before the final opt-in test was added. The final explicit Release actual CLI fixture passed (6.75 s) with native Python 3.13, preserving partial output and the old journal, refusing promotion, stopping the inert leaf and creating a separate fresh imported job. Final exact-snapshot serial ordinary checks: 135 Debug and 135 Release passed, zero failures and nine ignored opt-ins per profile. Formatting and strict Clippy passed. An earlier connection interruption prevented confirmation of the first full attempt; the complete serial reruns supersede it.

This is trusted-local cooperative cancellation, not an authenticated shared worker protocol, arbitrary process-tree proof, safe same-job resume, production release or formal milestone sign-off.

## Retained Job Object accounting
Cancellation plans also report `direct_child_reaped_observed` and `owned_job_empty_observed_before_close`. The latter is true only after the directly owned helper is reaped and the retained anonymous Windows Job Object reports zero active members. Multi-member jobs or failed accounting use kill-on-close with the observation false. `termination_proven` remains false. No authenticated terminal receipt, same-job resume or residual deletion.
