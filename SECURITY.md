# Security

## Supported scope and reporting

SoulForge is a development preview, not a security-certified V1.0 release.
Only the narrow, documented trusted-input fixtures are verified; do not use
this preview as an untrusted-code sandbox or a production isolation boundary.

Use authorized inputs, a trusted installation and a private local workspace
without concurrent writers. Keep secrets, private fixtures, reports and
workspace data out of public issues and commits. Report suspected issues
privately to Akshay with a sanitized reproduction.

The worker parses source on the host. Only use trusted files. Complex input can
exhaust parser resources. Job permissions limit file selection within the
worker. A failed write can leave a partial job directory.

Legacy verification passes source to disposable Linux containers over stdin.
The runner requests no network, no host mounts, a read-only root, a temporary
build directory, a non-root user, resource limits and a 45-second timeout per
container. It uses local image tags. Review those images before use.
The greeting fixture has passed a live Docker export regression; other inputs
and failure paths still need broader integration coverage. Avoid sensitive hosts.
Never run imported or generated programs directly on the host.

Studio displays supplied report contents. It does not authenticate them.
Review code and output before passing --approve. Checksums detect accidental
changes. They do not prove who created an archive.

The native CLI records copied input identity, artifact fingerprints and lifecycle
events under each project's .soulforge directory. It checks those bytes before
worker actions and uses a per-job lock for native writers. The journal is not
authenticated and direct Python-worker calls do not participate in its lock.
Use trusted local storage; this is not protection against hostile local writers.
Readers reject direct symbolic links and reparse entries but do not eliminate
all filesystem races or protect against malicious ancestor-directory changes.

The [static worker gate](docs/static-retry-2026-12-23.md) permits only exact reviewed eligible pre-child failures to retry, with a three-lifetime-start cap per tracked job/action. [Capture](docs/worker-capture-2026-12-23.md) retains at most 64 KiB per native worker output stream; overflow is rejected. [Static Analyze/Draft deadline](docs/static-deadline-2026-12-23.md) is 60 seconds after spawn, with a bounded direct-child reaping poll. It does not guarantee descendant termination or a generalized wall-clock resource bound; timeout and ambiguous completion preserve the unfinished action and refuse retry. Do not kill unrelated processes or infer cleanup from a worker acknowledgement.

The separate [native fixture v2 runner](docs/native-fixture-runner.md) uses the exact pinned cached image, observes actual sandbox settings before execution and requires separate stopped-container cleanup plus absence confirmation. Version 2 receipts are bound to plan/run/container and terminal evidence; local status refuses missing or altered receipts. This is not authenticated against a hostile workspace/daemon, and it does not authorize other source execution or legacy Verify/Export.

The native [status diagnostic](docs/status-diagnostic.md) fails closed: JSON
stdout contains a fixed diagnostic code/message and no partial project, source
bytes, input path or raw OS error. Exit status remains nonzero. Existing stderr
may include local error details: sanitize it before sharing. The CLI's review
view displays input and generated source locally; review output may contain
project data. A diagnostic, checksum or review display is not authorization,
identity attestation or evidence of safe execution. Studio consumer support
for the new envelope is pending independent review.

The optional [graph-edge inspection](docs/graph-plan.md) reports only validated
caller-declared logical edges without source access, dependency installation or
execution. Its authority is `none`. [Resource evidence v2](docs/resource-evidence-v2-proposal.md)
is a proposal only, not a new accepted measurement or security guarantee.

## Recovery and remaining security gates

Interrupted actions and partial outputs are retained rather than inferred to be
successful. A stale lock may remain after a killed process. Preserve the job for
inspection and import with a fresh ID; do not remove a lock while a writer may be
active. See [storage limits and interruption behavior](docs/days-3-7.md).

The [26 December integration checkpoint](docs/akshay-integration-checkpoint-2026-12-26.md)
records ordinary test coverage and the incomplete Windows live Studio harness.
[Hosted CI for a73ecb6](https://github.com/Aryabhatta001/SoulForge/actions/runs/51978892362)
passed both Windows and isolated jobs. This is not a comprehensive security
assessment. Release requires independent review of worker/run authentication,
owned process-tree cancellation and resume, general Verify/Export isolation,
third-party dependencies and fixture provenance, malicious-input and filesystem
race risks, and recovery/rollback evidence. Do not claim zero security findings
or V1.0 readiness until those gates are reviewed and accepted.

The [fresh recovery command](docs/fresh-recovery.md) requires explicit approval,
the reviewed revision and the exact copied-source digest, refuses preexisting
locks and destination directories, and imports only the checked bytes into a
new job. The old job's terminal process state remains unproven. It does not
adopt artifacts, terminate processes, or execute a recovered job; it is not
authorization to remove a stale lock or resume an interrupted job. It still
relies on the trusted local workspace and cooperative native writers.

The static worker ownership guard also attempts bounded direct-child cleanup
on post-spawn setup or polling errors. It does not convert an ambiguous outcome
into terminal evidence, nor kill a process selected by PID or name. Descendants
and container cleanup remain separate gates.

The [Windows contained static candidate](docs/windows-contained-static.md)
requires an explicitly configured native Python 3.13 executable, rejects
reparse aliases and uses a private kill-on-close Job Object plus a local
launch gate. Normal completion requires observed zero active job members.
Closing the job requests member termination but is not verified post-close
tree evidence; timeout remains unfinished. This is not an authenticated
channel, malicious-input sandbox or container cleanup mechanism.

The [static retry plan](docs/static-retry-plan.md) exposes only committed identity,
attempt counts and a typed advisory disposition. It never launches Python,
acquires or clears the writer lock, terminates a process, or accepts residual
output. Actual retry revalidates the exact identity and preconditions under the
writer lock. A trusted journal is not authenticated termination evidence.

The [fresh recovery lineage inspection](docs/fresh-recovery-lineage.md) checks
the previous committed journal prefix, new import event and copied source.
The bounded write-new record precedes publishing the new Imported event;
missing or changed metadata does not constitute verified lineage. This
trusted-local record is not signed, not process termination evidence, and
not an execution gate or permission to resume.

The [single-job native source package](docs/native-source-package.md) requires
the exact committed native greeting, an explicit reviewed manifest digest and
the existing writer lock. Native draft and package file sets reject unexpected
entries, including build.rs, .cargo and extra modules or executable files.
The package is unverified source only; no subprocess runs and no journal
transition, signature, sandbox or general Verify/Export authority is implied.


The [separate native single-job fixture runner](docs/native-single-fixture.md)
requires exact native package identity, an explicit plan digest and the job
writer lock. Only compiled-in Rust fixture inputs enter the pinned local
network-none container. No imported Python, arbitrary binaries, host mounts,
image pulls or v1 Verify/Export transitions. Actual pre-start sandbox projection,
terminal state and removal/absence receipts are checked; incomplete or changed
evidence is not promoted. Trusted local workspace/daemon remains required.

The [native fixture evidence export](docs/native-evidence-export.md) copies only fixed package and validated receipt paths under digest approval and a writer lock. No Docker configuration, executable, arbitrary path or subprocess. The export manifest is last; status rejects stale or altered evidence and unexpected/reparse entries. Trusted local workspace/daemon remains required.

The [exact Linux binary path](docs/native-binary-export.md) permits only previously verified fixed greeting bytes and explicitly approved plan; a distinct command in the same inspected offline sandbox streams at most 8 MiB of binary output. SHA and ELF identity, prior evidence, cleanup, exclusive files and result identities are checked. No arbitrary executable or host execution/release authority.

The [bounded native greeting repair](docs/native-bounded-repair.md) can execute only fixed project-authored broken and corrected Rust bytes under digest approval, a writer lock, bounded offline Docker and at most two compile attempts. Actual JSON diagnostic, prior executable hash, terminal cleanup and retained file identities are checked. No host mutation, arbitrary patch or generic retry/release authority.

The [integrated exact native handoff](docs/native-handoff.md) routes the familiar Verify/Export commands using an explicit digest option only; the fixed export requires all upstream receipt checks, a job writer lock, exclusive output and byte-by-byte reinspection. No executable is launched during handoff; legacy job state, authorization and trusted-local-workspace limitations are unchanged.

The [calibrated RAM benchmark](docs/native-greeting-memory-2026-12-27.md) requires explicit approval for the original exact source and fixed binary/hash, pinned cached images, inspected isolation, bounded test scope, terminal/absence receipts and true calibration before measuring. It is not a production benchmark or release authorization.

The [explicit differential CLI path](docs/differential-cli.md) requires digest approval of copied original and generated draft, uses separate inspected pinned offline sandboxes and a fixed zero-dependency lock, and exports only observed output and bounded Linux executable bytes under a second approval. No arbitrary host command, source mount, pull, implicit retry, job promotion or release authority. It assumes a trusted local daemon and workspace.

The [contained static cancellation request](docs/static-cancel.md) binds exact workspace/start/source identity, requires explicit digest approval and never scans or kills a PID from another process. The owning supervisor requests kill-on-close and retains an unfinished journal if terminal state is unproven; local markers are observations, not authentication. No lock-clearing or same-job resume authority.


Resource pair comparison accepts validated v1 evidence only. Local lesson review receipts bind exact canonical job and current evidence, never authorizing strategy execution. Owned Job Object accounting is observational, not authenticated termination. Static string-bundle assembly creates only a bounded, unverified source candidate; unsupported syntax or changed input fails closed.


## Configuration review
Treat review-bot findings as unverified until triaged. Never publish secrets or unreviewed code fixes. Changes to security boundaries, CI and repository-controlled configuration must go through a PR with failure tests and independent maintainer review. Deep scanner reports do not authorize executing code or modifying production state.
