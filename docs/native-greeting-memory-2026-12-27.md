# Calibrated exact greeting memory retest (27 December 2026)

Owner explicitly approved a new 20-pair run of the same original Python greeting and previously verified Rust executable. Both used one pinned Python-image Linux container on the same Windows host. A separate pinned Rust-image container rebuilt and checked the exact Rust bytes and compiled the small static C launcher. Actual sandbox restrictions and terminal/absence receipts were checked. No network, host mounts, image pulls, or unrelated code execution. The original Python SHA remained unchanged.

The setup Python process replaced itself with the small C launcher; each sample then forked and exec'd one program and measured monotonic start-to-exit time and Linux `wait4` per-child peak RSS. Before the 20 pairs, calibration measured 588 KiB for a tiny child and 33,356 KiB for a child touching 32 MiB, an exact 32,768 KiB increase. The launcher enforces this calibration threshold before starting the approved source.

| Observation | Python | Rust |
| --- | ---: | ---: |
| Successful exact executions | 20/20 | 20/20 |
| Median elapsed | 11.9572 ms | 0.9073 ms |
| Min–max elapsed | 11.1957–15.6608 ms | 0.6450–1.9640 ms |
| Median child peak RSS | 9,056 KiB (8.844 MiB) | 1,996 KiB (1.949 MiB) |
| Min–max child peak RSS | 8,976–9,084 KiB | 1,952–2,172 KiB |

All 40 stdout hashes matched, stderr was empty, and exit was zero. Every measured peak RSS was nonzero. Ratio of medians: **13.18x** launch-to-exit speed and **77.96%** lower observed child peak RSS for this exact greeting fixture. The earlier Python-launcher measurement was inconclusive; this is a separate calibrated run, not pooled data. RSS includes resident shared pages and any remaining pre-exec effects; it is not private bytes or full process-tree memory. Fresh process start is not OS cold-cache startup; caches were not flushed. Compilation is excluded from timings. No claim for other workloads, generalized performance, or formal milestone acceptance.

- Raw samples: [JSON](native-greeting-memory-2026-12-27.json).
- Original local CRLF SHA-256: `1d598407f689902d3fec4791e55b7652f849cdfd6fbb7e92acc39ee741e6dbcf`.
- Repository LF-normalized SHA-256: `173226d4bd22305b56d7660bd965aca893d9bae45bb003e0294a7cb350956f03`.
- Source SHA-256: `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5`.
- Rust binary SHA-256: `33a9c1084c878fa94b863431bb3eb348c0f5079dc093ce44b9430f7f129384dc`.
- C launcher source SHA-256: `51f066e2b0e3eb3b4ddd9b255d6bdc039cd312e521a45f68983715db262e1a47`; compiled SHA-256: `e56834240e7cb540e9ec7c54f1fb1d33a6d8badd65f490e595199ca0fc60cbe4`.
- Executed script SHA-256: `a0502fbda99e104e1b330e0a659ef94a660439c1dfb4faf95fe6b683651641a2`; repository script SHA-256: `e85b61adaf587a2c32b0ab85f295989d10c0936289ab93e1681194994e52db6d` (adds the exact C source hash assertion; already verified against the actual measured run).
- Owned build `7e7cb3bcfa29e81fd1cb1a00d3bf52f8112c301a73038d08b9032dfffd56a4c1` and benchmark `2077e66a0af8d3b7455d67f0de8cb852e4becb67b20a572b0838db4fb819f18a` both exited zero and were later independently confirmed absent.

Reproduction with fresh fixture execution approval, sufficient host RAM, and idle local Docker from repository root:
```powershell
python -I -B docs/tools/native_greeting_memory_benchmark.py --approve-20-ram-pairs
```
See the [C launcher](tools/native_greeting_rss.c). No general execution authorization.
