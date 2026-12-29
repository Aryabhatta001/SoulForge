# Paired resource comparison (v0.1.2 core checkpoint)

Use the read-only command:

```text
soulforge resource-compare JOB EVIDENCE.json --workspace WORKSPACE
```

The command accepts only existing resource-evidence v1 input that passes the
same job, exact revision, verified source/Rust/stdout, trial count, sample
order, bounded units and unique run identity checks as resource-report.
It returns a separate inspection envelope, not a new producer contract.
Each warm/cold group retains its original/candidate run ID pairs and gives
signed candidate-minus-original differences for startup milliseconds,
footprint bytes, sampled peak private/working-set bytes, last sampled CPU
milliseconds and peak observed process count. A negative difference means
the candidate measurement is smaller. Counts show lower/equal/higher,
along with min, median and max of paired differences. This is not the
difference of medians and does not divide by possibly zero baseline values.

Evidence bytes and job state are rechecked before returning; nothing is
written or executed. These statistics are supplied observations, not
attested measurements or an optimization/release decision. v1 readers and
stored raw bytes are unchanged. Short-run microseconds and producer/Studio
agreement remain separate; whole-process-tree acquisition and reproducible
matched resource profiling still need acceptance evidence.