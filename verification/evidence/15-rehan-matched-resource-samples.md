# Matched process-tree resource samples: greeting (v0.1 benchmark, v0.1.2 sampler)

- **Date:** 2026-12-26
- **Base commit:** `9ca2c21ea67d168ca3d17e813074056016ca7210` (`main`), plus the uncommitted `verification/resource_sampler.py` and `verification/test_resource_sampler.py`
- **Owner:** Rehan (`@Rehan-503`). **Reviewer:** pending
- **Raw evidence:** `verification/evidence/raw/15-greeting-resource-samples.json`, SHA-256 `cecc88696901f9a05a119e134aeae9e7af3dfb7b66f5bb867fb7b0a3befbc1b8`, 40 runs
- **Disposition:** the samples are real and matched, and they are preserved. **The native `resource-report` v1 evidence could not be produced** for this candidate (see "v1 format blocker"). This makes no performance, RAM-reduction or release claim. The v0.1 benchmark gate stays **HOLD**.

## Job and programs

| Item | Value |
| --- | --- |
| Job | disposable `greet`, `verification/greeting.py` imported, analyzed, drafted, verified (Docker) and exported with the real CLI |
| Source SHA-256 | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` |
| Verified Rust SHA-256 | `66bbf497585cdb4ea48d4930b337697adb6c3fe13b46939eaebcce29fe0ca960` |
| Verified stdout SHA-256 | `a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9` (`Hello, SoulForge!\n`) |
| Original | `python3.13 -I source.py`, host CPython 3.13.17 (uv), executable SHA-256 `06176065…027d` |
| Candidate | the verified draft built with `cargo build --release --offline` inside `rust:1.90-slim` (`sha256:7fa728f3678a…`, rustc 1.90.0, `--network none`), run natively on the host. Executable SHA-256 `1ac29e6d…6888` |
| Behavior | all 40 runs exit 0 and reproduce the verified stdout hash |

## Matching

- Same host: AMD Ryzen 7 7445HS, 12 logical CPUs, 15.6 GB RAM, Linux 7.3.9-zen1. ACPI platform profile `performance`, CPU governor `performance`.
- Same working directory, no arguments, empty stdin, stderr discarded.
- Each pair runs both programs back to back, and the order alternates (original first on even pairs, candidate first on odd pairs).
- 10 warm pairs, then 10 cold pairs. Before the warm trials, each program gets one unrecorded run.
- **Cold** means `posix_fadvise(DONTNEED)` on the program's own files before each run: the interpreter, libpython, the `lib/python3.*` tree and the source for the original, and the binary for the candidate. This is best effort and needs no root. It is not a reboot or `drop_caches`, and shared system libraries stay cached.

## Method (sampler `rehan-proc-sampler/1`)

- **Process tree:** the root process plus every descendant found through `/proc/<pid>/task/*/children`, polled in a tight loop with no sleep.
- **Memory:** working set is the sum of `smaps_rollup` `Rss`. Private memory is the sum of `Private_Clean + Private_Dirty + Private_Hugetlb`.
- **CPU:** `utime + stime` of the live tree plus the root's reaped-children time, in clock ticks (10 ms each). The raw file also keeps `wait4` CPU at microsecond resolution.
- **Time zero:** when `Popen` returns, after a successful exec. The fork/exec cost is recorded separately as `spawn_us`. Startup is time zero to the first stdout byte.
- **Footprint:** the original is the interpreter executable, plus libpython if present, plus the source bytes. The standard library is excluded, so this is a lower bound. The candidate is the executable bytes.
- **Rejected measure:** `wait4` `ru_maxrss` is about 20 MiB for **both** programs, because it includes the sampler's own memory, copied into the child before exec. It is kept as `maxrss_bytes_not_program_memory` and must not be used.

## Results (min / median / max per mode, 10 runs each)

| Mode | Program | Behavior OK | Wall µs | Startup µs | Peak working set KiB | Peak private KiB | CPU µs (wait4) | Polls | Max processes |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| warm | original | yes | 9544 / 11682 / 12668 | 7702 / 9464.5 / 10509 | 13228 / 13282 / 13352 | 2912 / 2916 / 2920 | 8768 / 11393 / 12187 | 44 / 80 / 94 | 1 |
| warm | candidate | yes | 466 / 720.5 / 971 | 374 / 567.5 / 815 | 2096 / 2296 / 2428 | 344 / 384 / 452 | 561 / 888 / 1109 | 2 / 4 / 6 | 1 |
| cold | original | yes | 10847 / 12886 / 14655 | 9294 / 10687 / 12199 | 13220 / 13264 / 13320 | 2908 / 2912 / 2916 | 10441 / 12231.5 / 13813 | 91 / 106.5 / 109 | 1 |
| cold | candidate | yes | 562 / 694.5 / 880 | 465 / 553.5 / 717 | 2284 / 2330 / 2400 | 340 / 388 / 456 | 685 / 827 / 1010 | 4 / 6 / 7 | 1 |

| Footprint | Bytes |
| --- | --- |
| original (lower bound, see method) | 64,006,673 |
| candidate | 452,608 |

How to read this:

- **The candidate's memory peaks are least reliable.** It lives under 1 ms and got only 2 to 7 polls, so its sampled peaks may miss the true peak.
- **"Cold" barely differs from "warm"**, which is consistent with partial eviction only.
- **The greeting mostly measures process start-up**, which says little about how a real workload would compare.
- **No conclusion follows.** This one workload does not show that the reconstruction uses less memory or runs faster.

## v1 format blocker (needs Akshay)

The sampler converts raw polls to `resource-report` v1 by grouping them into whole milliseconds and keeping the per-millisecond peaks. It refuses to write the file if **any** run cannot be represented, so no run is dropped or padded. The result was **20 of 40 runs not representable: every candidate run**. Each candidate run fell into only one distinct live millisecond, and v1 needs at least 2 strictly increasing whole-millisecond samples, with the last one at or after `startup_ms`, all taken while the process is alive.

Keeping only the candidate runs that happen to last longer would bias the sample toward the slower runs, so I did not do that.

To proceed, one of these is needed:

1. **Finer time units in the evidence contract.** For example, `elapsed_us`, or a final post-exit sample taken from the exit status (this is a shared-contract change for Akshay).
2. **A longer, licensed, agreed workload** for the matched benchmark. The PDF already requires additional fixtures for this.

## Checks run

| Check | Result |
| --- | --- |
| `python3 -I verification/test_resource_sampler.py` | 8 OK: conversion keeps peaks; refuses runs with one live millisecond, a late first sample, exit before startup, no stdout, or decreasing CPU; samples its own child; counts a helper process |
| `python3 -I verification/run_python_checks.py` | 27/27 (the new suite is discovered automatically) |
| Format acceptance (python vs python, 3+3 pairs, `/tmp` only, never recorded) | sampler v1 output accepted by `soulforge resource-report` (exit 0) |
| Helper inclusion (candidate `sh` runs python, then sleeps) | max processes 2 in all 6 runs, memory summed (about 19.1 MiB against about 13.3 MiB for Python alone) |
| Wrong-output candidate | `BEHAVIOR MISMATCH in 6 run(s); core evidence not written`, exit 1 |
| Existing output file | refused: `refusing to overwrite evidence` |
| Job with unfinished action (`crash`) | refused: `job must have committed verification and no unfinished action` |

## Studio dashboard check (0.1.2)

I loaded the real `soulforge resource-report` output from the format-acceptance check into the unmodified `studio/index.html`. The status line reads `greet / resource report (rev 9)`. Every metric shows a unit (`bytes`, `ms`, `processes`), along with sample counts, the run IDs of each implementation, peak process count (helper inclusion), all identity hashes and the qualification text. It makes no performance claim.

**Limit found:** cumulative CPU shows `0 ms` in every summary. v1 CPU comes from `/proc` clock ticks of 10 ms, measured relative to the first sample, and these runs last about 10 ms or less. Short workloads need the microsecond `wait4` CPU that the raw file keeps, or a finer v1 field. This is the same blocker as above.

## Limits

- **Patch-version mismatch:** the original ran on host Python **3.13.17**, but the verified image is **3.13.18**.
- **Toolchains:** the candidate was built with the verified toolchain but runs on the host's glibc, not inside the container.
- **Linux only:** Windows memory accounting (private bytes and working set through Win32) is not implemented, and the sampler exits with code 2 on other platforms. 0.4 and 1.0 need a Windows sampler.
- **Not attested:** the sampler itself is not attested, and the `resource-report` qualification still applies.
- **Fixture licence:** the greeting fixture's licence is still not confirmed.
