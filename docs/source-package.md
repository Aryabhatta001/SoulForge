# Source-only package
For an approved and committed exact multi-file greeting candidate:
- `soulforge bundle-package-plan greeting --workspace workspace` emits deterministic source/report manifest and SHA-256; no writes.
- `soulforge bundle-package greeting --workspace workspace --manifest-sha256 <plan hash> --approve` writes the twelve exact checked source/candidate files and final manifest in a distinct source-package directory. The candidate receipt SHA-256 is part of the approved plan. Exclusive directory reservation makes interrupted output retained and non-overwritable.
- `soulforge bundle-package-status greeting --workspace workspace` rechecks original source and candidate, package file set and all bytes against deterministic manifest.

Contains no executable, installer, signature or runtime verification. It does not modify the v1 job journal, grant export permission or assert release. Requires trusted local workspace without concurrent hostile writers, like the original store.
