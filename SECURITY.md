# Security

Use authorized inputs, a trusted installation and a private local workspace
without concurrent writers. Keep secrets, private fixtures, reports and
workspace data out of public issues and commits. Report suspected issues
privately to Akshay with a sanitized reproduction.

The worker parses source on the host. Only use trusted files. Complex input can
exhaust parser resources. Job permissions limit file selection within the
worker. A failed write can leave a partial job directory.

Verification passes source to disposable Linux containers over stdin.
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

Interrupted actions and partial outputs are retained rather than inferred to be
successful. A stale lock may remain after a killed process. Preserve the job for
inspection and import with a fresh ID; do not remove a lock while a writer may be
active. See [storage limits and interruption behavior](docs/days-3-7.md).
