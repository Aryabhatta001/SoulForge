# Security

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

Interrupted actions and partial outputs are retained rather than inferred to be
successful. A stale lock may remain after a killed process. Preserve the job for
inspection and import with a fresh ID; do not remove a lock while a writer may be
active. See [storage limits and interruption behavior](docs/days-3-7.md).
