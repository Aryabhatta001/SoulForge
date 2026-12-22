# Local timing evidence report (v1)

Use the native CLI to inspect a prior greeting measurement file against an
already verified job, without running Python or Docker:

    soulforge benchmark-report demo greeting-baseline.json --workspace PATH

The existing raw greeting baseline format is accepted as a candidate timing
record: UTC recording label, Python/Rust fixture SHA-256, Linux engine label,
the two matching image tags, image IDs, qualification, empty-container and
workload trials. Each implementation requires 3–32 balanced trials and
2–32 commands per workload trial. Rust must include a separate compile
measurement for every workload trial; Python must not. Durations are positive
finite milliseconds up to one hour. Reported tags must match the committed
verification record; image IDs are reported, not independently attested.

The read-only output has version 1, job ID and journal revision, verified
source/Rust/stdout hashes and the input evidence SHA-256. It summarizes
min/median/max and sample count separately for empty container, full workload,
first command, subsequent commands, and Rust compilation. Raw samples remain
in the original evidence file; keep it alongside the report.

This command does not collect timing, prove that trials were run, verify the
Docker image provenance, infer memory consumption or approve export. The
digest binds the supplied file to the reported source/job identity, not the
timing claims to a trusted measuring process. Never compare full Rust
build-and-run against Python command-only timing. An independent licensed
workload, warm/cold context, memory sampling and release review remain
separate acceptance gates. Existing committed artifacts and journal are not
changed.
