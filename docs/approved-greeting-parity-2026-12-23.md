# Akshay fixture provenance and exact Python/Rust greeting parity (23 Dec 2026)

Local combined main 652b49cc7c22a8d8064c26ea1c60188a57f92b1a, uncommitted scoped core review. No release, commit, push, signature or general adapter claim.

## Owner response and provenance

Akshay selected **Confirm provenance + approve test** when asked to confirm the listed Akshay fixtures were project-authored and Apache 2.0-permitted and approve execution only of the exact two-file Python greeting bundle in isolated local Docker, no network/host mounts, non-root and bounded resources, for output comparison with native Rust. This is owner-reported provenance and permission, not an independent origin investigation or a teammate confirmation. The existing Rehan provenance register remains intact; the following list records current bytes covered by the owner's response.

| Path | SHA-256 |
| --- | --- |
| `verification/greeting.py` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` |
| `verification/fixtures/job-manifests.json` | `2dde7d837ce80c24fabb8d7242ced2da483852abeda662494aec205da23b1218` |
| `schemas/fixtures/bundle-greeting/greetings.py` | `aeefca174b3643a42d7b218c35787db65a94a3645161ba840a518c962f9c1d54` |
| `schemas/fixtures/bundle-greeting/main.py` | `686de70cd4d82074ae45bd71952d9c14f8e9d68b28b0d391bdc9d6417c28c3b3` |
| `schemas/bundle-greeting-manifest.json` | `406c239f9487e69fec6d112b96cf6da3c542ecc61c61ceaee069b3464bf5010d` |
| `schemas/bundle-greeting-graph.json` | `4ca3e2ec9f34de75772d88d375db67f484b15414efcc7d9865197cf04ac2c6ba` |
| `schemas/bundle-greeting-spec.json` | `84fb3494f415a8c6f81f240f3add8d82543c563213c7783b4edd44f7186eba6a` |
| `schemas/example.json` | `1733fc25a273a5ba68072e1783e362775333c4ef28f48d10024d82b08d0d250d` |
| `schemas/invalid.json` | `78b94c594a11f0e0e95e495a66888c3adef25f7882fe99577b85cac589e46bfe` |
| `schemas/analysis.json` | `438b86828addff3f60cba408642fa6c5eb3055f492afe8cee05cb78685b98d24` |
| `schemas/contract.json` | `8c33f77e429caa4ebb9acc049da4ae61171df1eed68564645b1560b08f23f20b` |
| `schemas/ir.json` | `62314b76785100c50866521b19e083fc2df76c6bfe6e9d14778b28ec97b5ce98` |
| `schemas/project.json` | `85b242fd0add2788813b4919aa0829f1ddea27fb09131bf92035363bc36d7639` |
| `schemas/events.json` | `6caf2c3b69d4945782f398bb13e5386e716c23250d45fa70a3dc30775661ebc1` |
| `schemas/app-spec.json` | `b9735765240468c5f9fc6b9c71aafa6a3e5ae491deab3806d302fe70ed558789` |
| `schemas/module-graph.json` | `d7dd7da39dd83a13d2d80c54d3dc8cfcb09c4a3352b3ed3cdcd9f2bea22a1ff0` |
| `schemas/worker-outcome.json` | `269059d2991865c534dddc0a9e96a14b2a6f485f37ce2987fc91bfef138f813a` |
| `schemas/worker-outcome-handoff.json` | `749130138b79a2f6ff553527142b7f96eb6b233480384c1b3ae3320cf89362e8` |

Rudra's swap_args.py, keyword_arg.py and inventory-v2.example.json and Rehan's four synthetic Studio worker-outcome examples retain separate owner confirmation requirements. Third-party dependencies/assets, shared contract acceptance, formal gate evidence and release review remain open.

## Executed exact approved bundle

Both source bytes independently verified against the bundle manifest and inspected before execution: greetings.py (45 bytes, a single function returning a formatted hello string) and main.py (85 bytes, imports that function and prints its result under the main guard). No other original fixture was executed in this parity check. Exact bytes rehashed before and after execution; both unchanged.

### Original Python observation

- Pinned cached official Python Linux/amd64 image ID and repository digest: sha256:608ead88b4be5e5f73e861b3fc7cc07076c9565a907051140a252e4d7be36534.
- Run ID: soulforge-approved-python-3b8ab773c415417589bef118aa5e748d; container e80f80543b39cfd6a5b161c41e371bdedb68745cd8bd2013b198e686ab10d693.
- Local Docker Desktop Linux daemon, fresh empty Docker CLI config, fixed image ID and pull=never; no configured remote host or registry auth. Before start, inspected exact ID, image, label, created state, user 65534:65534, network none, read-only root, no host mounts or devices, nonprivileged, cap-drop ALL, no-new-privileges, 64 PID, 768 MiB memory, one CPU, bounded 128 MiB tmpfs (rw,noexec,nosuid,nodev). Original bytes streamed on stdin (no mount), with exact byte counts and in-container SHA-256 check.
- Fixed script: create /tmp/fixture, cd there; dd bs=1 count=45 status=none > greetings.py, sha256sum -c --status using exact above hash; dd bs=1 count=85 status=none > main.py, same hash check; exec python -B -S -E main.py. Container start/attach timeout 20 seconds, Docker client requests bounded. It completed normally; no stop needed.
- Observed stdout hex 48656c6c6f2c20536f756c466f726765210a (Hello, SoulForge! plus LF), SHA-256 a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9. No stderr. Direct CLI exit 0, inspected exact container exited 0. Removed exact stopped ID only (no force), and read-only container list confirmed absent.

### Re-executed locked native Rust observation

Command: set SOULFORGE_NATIVE_FIXTURE_TEST=1 and run cargo test -p soulforge --locked --offline --test bundle exact_approved_multifile_bundle_assembles_fixed_unverified_candidate_once -- --exact --nocapture; PASS 1/1, 2.53s.

- Pinned cached Linux Rust image ID sha256:7fa728f3678acf5980d5db70960cf8491aff9411976789086676bdf0c19db39e; exact fixture plan SHA-256 5d834a5ed00daf57cbd4900327f70968d1765176813b52dbbea86aaf7f4344db.
- Run ID soulforge-native-34260-1798026342299200300, container 581bd846ab3aa1a41efbd426de4e5b597ab1417d56db3f9571e6f5b8d45fd272. Existing narrow runner verified network-none bounded owned fixture, locked/offline/frozen Cargo and exact expected output, terminal identity, non-force cleanup and persisted result comparison. The native runner's own report correctly scopes itself to no original execution; the separate Python observation above is what enables this additional comparison.
- Observed executable SHA-256 a8ca27f6f7afd019a8a3356ffaa08ab0c79f9143c2078c493faf88f413b988ce, stdout SHA-256 a4f65dc00d017e15f14c088933c13d1fe20af0db6af04d007b1eca2d3ae7efe9, exit 0, exact expected stdout and empty stderr per the runner.

**Scoped verdict: PASS** for this exact two-file greeting's stdout, stderr absence and exit code. This is author-observed local fixture parity, not independent reviewer evidence, general behavioral equivalence, measured resource improvement, Windows executable acceptance, v1 Verify/Export, process-tree lifecycle proof or formal milestone/release approval. No network pulls, mounts, export or actual application execution.
