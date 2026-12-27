# Exact greeting paired benchmark (27 December 2026)

Akshay explicitly approved 20 exact Python/Rust comparisons. The original
project-authored Python source was hash-checked before and after. Rust was
rebuilt in the fixed cached Rust image and the resulting Linux x86-64 artifact
was required to match the verified export SHA exactly. Both programs then ran
in one pinned Python Linux sandbox on the same Windows host, alternating which
program ran first in each of 20 pairs. Each invocation used the same greeting
and verified byte-identical stdout, empty stderr and exit zero. Both sandbox
configurations were inspected; containers exited and were removed without
force, with absence confirmed. No host mounts, network or pulls.

| Observation | Python | Rust |
|---|---:|---:|
| Valid executions | 20/20 | 20/20 |
| Median launch-to-exit | 12.473 ms | 0.876 ms |
| Observed child peak RSS | 26,832 KiB | 26,832 KiB |

Ratio of medians: 14.24x for this specific greeting startup observation. The
clock measures parent process spawn-to-wait completion, not isolated code
execution or end-to-end startup of Docker. No OS cold-cache reset or separate
compile-time baseline; pair order alternates. The Linux wait4 peak RSS samples
are identical and can include inherited/spawn pre-exec effects, so memory
results are inconclusive for application memory and do not demonstrate savings.
Do not generalize the timing to other applications or claim formal v0.1 acceptance.

Raw 20-pair data: [JSON](native-greeting-benchmark-2026-12-27.json),
Repository LF-normalized SHA-256 58829985db6ba082a86a82b8cf5e3bf2972c62e94d5ab6b0b87e99f4116fd479 (original local CRLF bytes SHA-256 ceb6fed072b1515035befc79ff9ea275dede34fa91b352e0943df6c5e89eae61).
Reproduction script: [local Windows Docker benchmark](tools/native_greeting_benchmark.py).
The script requires explicit approval argument and exact pinned source and
artifact identities; it does not pull images. The published script adds a
guard against disabled assertions to the executed local script (executed
script SHA-256 637dc0ab1df86f1c9161940b48050d3ee21073df638590366e8c7e502c0b62aa).

Run from repository root with the approved local Python interpreter:
```powershell
python -I -B docs/tools/native_greeting_benchmark.py --approve-20-pairs
```
Only execute with permission for the original fixture and a safe idle Docker
host. No general benchmark framework, cold-start or memory acceptance implied.

Follow-up: the separately owner-approved [calibrated RAM retest](native-greeting-memory-2026-12-27.md) resolved the identical-RSS problem for this exact fixture. Do not pool runs or claim general memory/cold-cache evidence.
