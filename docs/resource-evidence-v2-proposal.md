# Proposed resource evidence v2: short process runs

Status: **Akshay core proposal for producer and Studio review; HOLD**.
The matched Linux runs in `verification/evidence/15-rehan-matched-resource-samples.md`
are useful observations, not v1 evidence for the short candidate. Do not round
sub-millisecond measurements up to a required millisecond or duplicate a poll.
Preserve v1 readers, stored bytes and all prior evidence.

Proposed v2: explicit `version: "2"`; retain all existing identity and exact
revision/source/Rust/stdout/environment/workload bindings, unique run IDs,
paired warm/cold ordering and scope labels. Replace time quantities with
nonnegative integer microseconds (`elapsed_us`, `startup_us`, `cpu_us`),
with bounds scaled from v1. CPU is sampled cumulative whole-tree CPU relative
to the first live sample, not continuously observed CPU. A short run may have
one live sample; require at least one real live sample, and record the separate
terminal observation (`wall_us`, exit status, stdout digest and measured clock
resolution). Require monotonic live sample times within the terminal wall time,
startup no later than terminal wall, successful exit and exact expected stdout.
Do not manufacture a terminal memory sample after a process exits. A single
sample is a sampled observation, not a peak guarantee. No live sample means
reject resource evidence, not zero memory. Unknown startup means no passing
startup comparison. Clock resolution must be recorded; zero CPU below its
resolution is not evidence that the program used no CPU.

If a sampler supplies a terminal CPU measure, name the measurement scope
explicitly. Linux wait4 usage including pre-exec fork is not a clean whole-tree
CPU measurement; preserve it separately with its caveat, not as a replacement
for sampled tree CPU. Windows process accounting remains unimplemented. Need
matched environment and runtime provenance, identical behavior and independent
review before interpreting performance. Distinct warm/cold statistics and
raw samples remain available; no automatic speed or memory superiority claim.

Next: Rehan/Rudraraj review sampler representability and units; Akshay adds an
explicit versioned parser/report and synthetic short-run rejection tests after
the field contract is agreed. Studio must show units and sample limitations;
keep v1 accepted only under its original rules. A longer licensed workload is
a valid alternative, but do not substitute it for a missing v2 receipt.
