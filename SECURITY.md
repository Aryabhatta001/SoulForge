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
