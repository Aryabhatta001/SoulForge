# Resource evidence v1 (V0.1.2 foundation)

`resource-report JOB FILE` validates supplied paired original/candidate
whole-process-tree-labelled samples against a committed verified job revision,
source, Rust and verified stdout hashes. The single shared environment/workload
fingerprints, labels and toolchain ID are caller-provided; run IDs must be
unique. At least three warm and three cold paired trials are required (up to
20 each); each run records 2–128 strictly ordered samples from elapsed zero,
nondecreasing cumulative CPU milliseconds, process count, private and working
set bytes, plus startup milliseconds and executable footprint bytes. Separate
sampled initial/peak, process count, CPU, startup and footprint summaries retain
min/median/max; no measured superiority or continuous peak claim.

After separate human review of the exact evidence, `record-resource JOB FILE
--revision N --evidence-sha256 HASH --approve` stores the raw bytes immutably
under the local tracked project's `.soulforge/metrics` using the existing
exclusive writer and content digest. A byte-identical resubmission is
idempotent, publication uses create-new/hard-link, at most 32 local file entries
are allowed, and no data is silently erased. `recorded-resource JOB HASH`
revalidates content hash and exact current verified revision. Stale evidence
is retained but not presented as current. No job event or state is advanced.

This is a durable evidence consumer, not an OS sampler or process-tree
lifecycle integration. The supplied context, whole-tree label and warm/cold
claim are not attested. Rehan must define and reproduce actual process sampling
including helpers, matched host/power/runtime and raw provenance; the worker
must provide negotiated run ownership and safe lifecycle. Do not claim RAM
reduction, performance or release acceptance from the synthetic fixture.
