# Fixture Provenance and Permission Record

- **Commit:** `6669b0b` (`main`)
- **Maintainer:** Rehan (`@Rehan-503`)
- **Policy note:** Per `MAINTAINERS.md:27`, the repository `LICENSE` (Apache License 2.0) covers project source only and *"does not establish third-party or fixture rights."* All fixture licenses below are marked `not confirmed` unless explicitly established otherwise in the repository.

## How fixtures were discovered

Grepped tests in `verification/` and `crates/` for fixture/example paths:

```bash
grep -rn -E 'greeting\.py|job-manifests\.json|swap_args\.py|keyword_arg\.py|verification/fixtures|schemas/.*\.json|include_bytes!|include_str!|fixtures/' verification/test_*.py crates/
grep -rn -E 'schemas/|verification/|fixtures/|greeting\.py|swap_args|keyword_arg|job-manifests|inventory-v2' verification/test_*.py
grep -n -E 'schemas/|verification/' verification/studio.cjs
```

## SHA-256 commands used

```bash
sha256sum verification/greeting.py verification/fixtures/job-manifests.json verification/fixtures/swap_args.py verification/fixtures/keyword_arg.py verification/fixtures/studio/*.json
sha256sum schemas/fixtures/bundle-greeting/*.py schemas/bundle-greeting-*.json schemas/example.json schemas/invalid.json schemas/analysis.json schemas/contract.json schemas/ir.json schemas/project.json schemas/events.json schemas/app-spec.json schemas/module-graph.json schemas/worker-outcome.json schemas/worker-outcome-handoff.json
sha256sum intelligence/proposals/inventory-v2.example.json
```

Authors come from `git log --format='%an' -- <path>`.

## 1. Fixtures under `verification/`

| Path | Purpose | Used by tests | SHA-256 | Git author | Origin / permission | License |
| --- | --- | --- | --- | --- | --- | --- |
| `verification/greeting.py` | Single-file greeting fixture (`greet` + `print`) | `verification/test_cli.py`, `test_pipeline.py`, `test_worker.py`, `studio.cjs`; `crates/core/src/store/assembly.rs`, `tests/project_store.rs`; `crates/cli/tests/native_assembly.rs`, `spec_plan.rs`, `benchmark_report.rs` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | Akshay Sharma | `README.md:205-206`: *"The greeting fixture was written for this project without external source."* | not confirmed |
| `verification/fixtures/job-manifests.json` | 32 shared valid/invalid v1 job manifest cases | `verification/test_worker.py:39`; `crates/core/tests/contracts.rs:13` | `2dde7d837ce80c24fabb8d7242ced2da483852abeda662494aec205da23b1218` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `verification/fixtures/swap_args.py` | Supported positional string-function call fixture (`swap`) | `verification/test_pipeline.py:60` | `ed1669d6d7bf788ccc610547a6a9d51643a7c214935e84a9494cb21d83d4b76c` | Rudrarajsinh Rana | origin NOT RECORDED; owner to confirm: Rudraraj (`@Rudrarajsinh-Rana`) | not confirmed |
| `verification/fixtures/keyword_arg.py` | Unsupported keyword-argument call fixture (rejected by translator) | `verification/test_pipeline.py:67,74`; `verification/test_repair.py:86` | `c98373559223cd4a3ab045600a3cad674511157093bdc5eae23189f5c62587ca` | Rudrarajsinh Rana | origin NOT RECORDED; owner to confirm: Rudraraj (`@Rudrarajsinh-Rana`) | not confirmed |
| `verification/fixtures/studio/worker-outcome-completed.json` | Synthetic `worker_outcome_inspection` sample (completed candidate) | `verification/studio.cjs:123` | `33bd90e5b2089cce9c7d89fd8949fdb4c400e3955a833250b101b15efb780908` | REHAN-503 | Marked `synthetic` inside `qualification` field (team-written for Studio mock); owner to confirm: Rehan (`@Rehan-503`) | not confirmed |
| `verification/fixtures/studio/worker-outcome-failed.json` | Synthetic `worker_outcome_inspection` sample (failed outcome) | `verification/studio.cjs:135` | `66041fa2c95f0fea48dcb8bcdf581d39386a8b79a70f08e50957fee345d5caa3` | REHAN-503 | Marked `synthetic` inside `qualification` field (team-written for Studio mock); owner to confirm: Rehan (`@Rehan-503`) | not confirmed |
| `verification/fixtures/studio/worker-outcome-cancelled.json` | Synthetic `worker_outcome_inspection` sample (cancellation ack) | `verification/studio.cjs:146` | `f79671b6ff24416a20f312d4b60cf95f5a4b8e0eaf68e3f027242c1191522ecd` | REHAN-503 | Marked `synthetic` inside `qualification` field (team-written for Studio mock); owner to confirm: Rehan (`@Rehan-503`) | not confirmed |
| `verification/fixtures/studio/worker-outcome-mismatch.json` | Synthetic `worker_outcome_inspection` sample (identity/action mismatch) | `verification/studio.cjs:156` | `1aa4011c6c3c428d39ddc4e7590e0b7022bcd2aa7c95cc621eed44698a40643f` | REHAN-503 | Marked `synthetic` inside `qualification` field (team-written for Studio mock); owner to confirm: Rehan (`@Rehan-503`) | not confirmed |

## 2. Bundle fixtures and schema examples referenced by tests

| Path | Purpose | Used by tests | SHA-256 | Git author | Origin / permission | License |
| --- | --- | --- | --- | --- | --- | --- |
| `schemas/fixtures/bundle-greeting/greetings.py` | Multi-file greeting bundle module | `crates/cli/tests/bundle.rs:25,153` | `aeefca174b3643a42d7b218c35787db65a94a3645161ba840a518c962f9c1d54` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/fixtures/bundle-greeting/main.py` | Multi-file greeting bundle entry module | `crates/cli/tests/bundle.rs:26,115,158` | `686de70cd4d82074ae45bd71952d9c14f8e9d68b28b0d391bdc9d6417c28c3b3` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/bundle-greeting-manifest.json` | Multi-file greeting bundle manifest | `crates/core/src/store/bundle_assembly.rs:13`; `crates/cli/tests/bundle.rs:161` | `406c239f9487e69fec6d112b96cf6da3c542ecc61c61ceaee069b3464bf5010d` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/bundle-greeting-graph.json` | Multi-file greeting bundle module graph | `crates/core/src/store/bundle_assembly.rs:14`; `crates/cli/tests/bundle.rs:162` | `4ca3e2ec9f34de75772d8d375db67f484b15414efcc7d9865197cf04ac2c6ba` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/bundle-greeting-spec.json` | Multi-file greeting bundle app spec | `crates/core/src/store/bundle_assembly.rs:15`; `crates/cli/tests/bundle.rs:163` | `84fb3494f415a8c6f81f240f3add8d82543c563213c7783b4edd44f7186eba6a` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/example.json` | Valid v1 job manifest example | `verification/test_worker.py:26,33,48`, `studio.cjs:31`; `crates/core/tests/contracts.rs:7,188`, `project_store.rs:47`; `crates/cli/tests/validate.rs:23,59,131` | `1733fc25a273a5ba68072e1783e362775333c4ef28f48d10024d82b08d0d250d` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/invalid.json` | Invalid v1 job manifest (path escape) | `verification/test_worker.py:27`, `studio.cjs:35`; `crates/core/tests/project_store.rs:544`; `crates/cli/tests/validate.rs:34` | `78b94c594a11f0e0e95e495a66888c3adef25f7882fe99577b85cac589e46bfe` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/analysis.json` | Static v1 analysis output example | `verification/studio.cjs:33`; `crates/core/tests/project_store.rs:70,464,474,567,575`; `crates/cli/tests/native_assembly.rs:35`, `spec_plan.rs:41,88`, `benchmark_report.rs:34` | `438b86828addff3f60cba408642fa6c5eb3055f492afe8cee05cb78685b98d24` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/contract.json` | Greeting behavior contract v1 example | `verification/test_pipeline.py:29`, `studio.cjs:45`; `crates/core/src/store/assembly.rs:48`, `tests/contracts.rs:8`, `project_store.rs:89`; `crates/cli/tests/validate.rs:41,45,64,73`, `benchmark_report.rs:42` | `8c33f77e429caa4ebb9acc049da4ae61171df1eed68564645b1560b08f23f20b` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/ir.json` | Inventory IR v1 example | `verification/studio.cjs:68`; `crates/core/tests/project_store.rs:560` | `62314b76785100c50866521b19e083fc2df76c6bfe6e9d14778b28ec97b5ce98` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/project.json` | Project status v1 example | `verification/studio.cjs:78`; `crates/core/tests/project_store.rs:558` | `85b242fd0add2788813b4919aa0829f1ddea27fb09131bf92035363bc36d7639` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/events.json` | Ordered job events v1 example | `verification/studio.cjs:98`; `crates/core/tests/project_store.rs:555` | `6caf2c3b69d4945782f398bb13e5386e716c23250d45fa70a3dc30775661ebc1` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/app-spec.json` | Draft AppSpec v1 example | `crates/core/src/store/assembly.rs:12`; `crates/cli/tests/native_assembly.rs:40,95`, `spec_plan.rs:31,68` | `b9735765240468c5f9fc6b9c71aafa6a3e5ae491deab3806d302fe70ed558789` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/module-graph.json` | Sample module graph JSON | `crates/cli/tests/graph_plan.rs:19,40` | `d7dd7da39dd83a13d2d80c54d3dc8cfcb09c4a3352b3ed3cdcd9f2bea22a1ff0` | Akshay Sharma | origin NOT RECORDED; owner to confirm: Akshay Sharma (`@Akshay82480sharma`) | not confirmed |
| `schemas/worker-outcome.json` | Synthetic draft worker-outcome failure sample | `crates/core/tests/worker_outcome.rs:7`; `crates/cli/tests/validate.rs:114,123,142` | `217fac2ef3a493eb5617c45ad166116cf22088927fa2b822f5f92caff8cc6733` | Akshay Sharma | `docs/worker-outcome.md:12`: *"a synthetic draft failure, not a live job."* | not confirmed |
| `schemas/worker-outcome-handoff.json` | Synthetic shared worker-outcome handoff sample | `crates/cli/tests/protocol_acceptance.rs:197` | `ab93f565ef988dfdb46a0e2a2352cee42472b426b9ea37ebf637a4634f927850` | Akshay Sharma | `docs/shared-worker-handoff.md:3`: *"the same synthetic sample"* | not confirmed |
| `intelligence/proposals/inventory-v2.example.json` | Draft inventory v2 example JSON | `verification/test_inventory.py:15` | `1876f4a20391cbfef7be2deb5aa480e9555b6ef467e05bc66df6dcbde25a7745` | Rudrarajsinh Rana | origin NOT RECORDED; owner to confirm: Rudraraj (`@Rudrarajsinh-Rana`) | not confirmed |

## Open questions

- **Rudraraj (`@Rudrarajsinh-Rana`):** Please confirm that `verification/fixtures/swap_args.py`, `verification/fixtures/keyword_arg.py`, and `intelligence/proposals/inventory-v2.example.json` were written solely for SoulForge without external source, and confirm their license terms.
- **Akshay (`@Akshay82480sharma`):** Please confirm provenance and license terms for `verification/fixtures/job-manifests.json`, `schemas/fixtures/bundle-greeting/*`, `schemas/bundle-greeting-*.json`, and the remaining `schemas/*.json` test examples.
- **Standing rule:** All SoulForge fixtures must be authorized, licensed, and either team-written without external source or explicitly permissioned before release.

## 3. Studio fixture re-check (2026-12-26)

- **Commit checked:** `9cb7487bc7e09223aac8a5b19f85433d5a787880` (`main`)
- **Environment:** Linux x86_64, Node 22.23.2
- **Commands:** `sha256sum verification/fixtures/studio/*.json`; `git log --format='%an' -- <path>`; `git log --diff-filter=A --format='%h' -- <path>`; `node verification/studio.cjs`

### 3.1 The four worker-outcome fixtures

All four hashes match section 1. Every file has only one git author (`REHAN-503`), was added in `6669b0b`, has `"authority": "none"`, and has a `qualification` beginning `synthetic —`. None of them contains third-party content: each one only references this repository's `verification/greeting.py` hash and invented job/run IDs.

**Mutation check (temporary copy under `/tmp`, repository untouched).** In each fixture I changed `authority` to `"core"`, incremented `revision`, or set `state` to `"verified"`, then ran `node verification/studio.cjs`.

| Fixture | `authority` changed | `revision` changed | `state` changed |
| --- | --- | --- | --- |
| `worker-outcome-completed.json` | detected | detected | detected |
| `worker-outcome-failed.json` | detected | detected | detected |
| `worker-outcome-cancelled.json` | detected | detected | detected |
| `worker-outcome-mismatch.json` | detected | detected | detected |

Before this re-check, changes to `revision` and `state` in `cancelled` and `mismatch` were **not detected**, because `verification/studio.cjs` did not assert the committed-state line for those two. I added assertions for `Job state (committed)  imported (rev 2)` and `Unfinished action  analyze` to both. After that change, `node verification/studio.cjs` passes and all 12 mutations are detected.

**Licence / permission:** still `not confirmed`. Rehan (`@Rehan-503`) is the author and must state the permission scope himself, for example: "written solely for SoulForge without external source, Apache 2.0, distribution permitted". This record does not assume it.

### 3.2 Studio fixtures not listed in section 1

These files were added after section 1 was written. All are authored by `REHAN-503` and used by `verification/studio.cjs`. Licence for all: `not confirmed`.

| Path | Added in | SHA-256 | Synthetic marker |
| --- | --- | --- | --- |
| `verification/fixtures/studio/inventory-v2-valid.json` | `909c784` | `6049d535cbe91e073cd79e5799af6fddfb83e046ee09ea546bbf526c3014c68a` | `qualification: synthetic — …` |
| `verification/fixtures/studio/inventory-v2-unknowns.json` | `909c784` | `2e6baaa35c720abe54150544f6812a9c47d3da1d2e54e7c82f0e7ad0443da71c` | `qualification: synthetic — …` |
| `verification/fixtures/studio/inventory-v2-malformed.json` | `909c784` | `984ac125ad7ed9d72783265c9d44abcbad039ee392b0fbe63b686a8d76d2cfac` | `qualification: synthetic — …` |
| `verification/fixtures/studio/review-plan-valid.json` | `fbda45e` | `be49f1c2d3d6e538f87d97d1c42f4dc90361d626cb02dd31a51ddac6e4bb583d` | `qualification: synthetic — …` |
| `verification/fixtures/studio/review-plan-malformed.json` | `fbda45e` | `de8cf753ebf177ba25abe7cfb4737ec16c04f478a180ba8df267118e952a6c6c` | `qualification: synthetic — …` |
| `verification/fixtures/studio/attempt-plan-valid.json` | `fbda45e` | `6930f1f81f6fc40edc462e217d76fce46803d38b176395f66dd109520af47d58` | `qualification: synthetic — …` |
| `verification/fixtures/studio/attempt-plan-malformed.json` | `fbda45e` | `23beb98d9369ac03757b61a6a3b2afc93d24bdd082f4eb657afa9278433d1f8c` | `qualification: synthetic — …` |
| `verification/fixtures/studio/benchmark-report-valid.json` | `fbda45e` | `f56ebfadfa74c60ef3943eabf51d9f458e5f3a9d77f8e6c398441f28653ba6c1` | `qualification: synthetic — …` |
| `verification/fixtures/studio/benchmark-report-malformed.json` | `fbda45e` | `d85f66c470424c3b092d5196eb77980af502640bce27ff07543db774d6ef174c` | `qualification: synthetic — …` |
| `verification/fixtures/studio/resource-report-valid.json` | `fbda45e` | `4a1364da6596161ef9d4e04524b3c3786efe95982cae27ce7c3d168df95967e6` | `qualification: synthetic — …` |
| `verification/fixtures/studio/resource-report-malformed.json` | `fbda45e` | `751325038667dcb4371b55b9ebd9879d0087c1fe924fb5ce89c3e5582c3c1f63` | `qualification: synthetic — …` |
| `verification/fixtures/studio/recovery-plan-valid.json` | `fbda45e` | `234da69acc68ada555f446fb0a034ee41d2b70c9e04d1dcee3bc5ce58a183227` | **none** (no `qualification` field) |
| `verification/fixtures/studio/recovery-plan-malformed.json` | `fbda45e` | `5983336af6db93de0df30ec2f5d13946e14771b799b91463717fc98abd860aa8` | **none** (no `qualification` field) |

The two recovery-plan fixtures carry no in-file synthetic marker. They follow the shape of Akshay's native `recovery-plan` output, so adding a field could make them stop matching that contract. They are recorded here as team-written synthetic samples, and no field was added.

### 3.3 Still open

- Rehan: confirm licence/permission scope for the 17 Studio fixtures.
- Rudraraj and Akshay: the confirmations requested under "Open questions" above are still outstanding.

### 3.4 Experience-ledger fixtures (added 2026-12-26)

Both files were written by Rehan's working session for the Studio experience-ledger view, and both are used by `verification/studio.cjs`. Each carries a `qualification` field beginning `synthetic —`, and the IDs and digests in them are invented. Licence: `not confirmed`.

| Path | SHA-256 | Purpose |
| --- | --- | --- |
| `verification/fixtures/studio/experience-report-valid.json` | `82073d04c0efd71599c9ccaf53c3f736537fd32aa7185e064483a498476381a6` | One proposal in each status: `proposed`, `stale`, `expired`, `revoked` |
| `verification/fixtures/studio/experience-report-malformed.json` | `40987986989774664568d85ce27e84528e264a3f353ebdc6a758a63d8dd5d96a` | Unknown status `approved`; must be rejected |

### 3.5 Correction (2026-12-26)

I checked all 40 path/hash pairs in this file against the files at commit `f918c28`: 39 match and 1 does not. In section 2, the `schemas/bundle-greeting-graph.json` hash was recorded with one digit missing (63 characters). The file itself is unchanged; only the record is wrong.

| Path | Recorded (wrong, 63 chars) | Actual SHA-256 |
| --- | --- | --- |
| `schemas/bundle-greeting-graph.json` | `4ca3e2ec9f34de75772d8d375db67f484b15414efcc7d9865197cf04ac2c6ba` | `4ca3e2ec9f34de75772d88d375db67f484b15414efcc7d9865197cf04ac2c6ba` |

### 3.6 Captured core outputs for the Studio graph views (added 2026-12-26)

These are unmodified stdout captures from `target/debug/soulforge` at commit `f918c28`, used by `verification/studio.cjs`. They are produced from repository inputs whose origin is already listed above (`schemas/module-graph.json`, which is synthetic, and the bundle-greeting fixture), so they inherit those inputs' licence status: `not confirmed`.

| Path | SHA-256 | Command |
| --- | --- | --- |
| `verification/fixtures/studio/graph-plan-captured.json` | `3229c09e14f8b505cd35c112ee37d14ea124e92505a29797c97877b40e7f30c9` | `soulforge graph-plan schemas/module-graph.json` |
| `verification/fixtures/studio/bundle-graph-captured.json` | `c998bd0770d9b10c32ceda66056d02c4c2b0e48661417ac97bd272ffa3d19011` | `soulforge bundle-graph greeting schemas/bundle-greeting-graph.json` after `bundle-import` |
| `verification/fixtures/studio/adapter-registry-captured.json` | `489a54f034ef6afb5233a245dfff78e46a9e8efca20553905d293e769dc18992` | `soulforge adapter-registry` |

### 3.7 Owner licence confirmation: Rehan's synthetic Studio fixtures (2026-12-26)

- **Confirmed by:** Rehan (`@Rehan-503`), owner and sole git author of the files below
- **Commit at confirmation:** `e73f354bb10a8b64d21a9c9682f5510fa6420fa3` (`main`)
- **Statement, verbatim:** "The 19 synthetic Studio fixtures were written by me for SoulForge with no external source. Licence: Apache 2.0, same as the repository. Permission: may be used, modified and distributed with SoulForge."

This is an owner-reported confirmation, not an independent origin investigation. It covers only the exact bytes listed here; a changed file needs a new confirmation. For these 19 files it supersedes the `not confirmed` entries in sections 1, 3.1, 3.2 and 3.4.

| Path | SHA-256 |
| --- | --- |
| `verification/fixtures/studio/attempt-plan-malformed.json` | `23beb98d9369ac03757b61a6a3b2afc93d24bdd082f4eb657afa9278433d1f8c` |
| `verification/fixtures/studio/attempt-plan-valid.json` | `6930f1f81f6fc40edc462e217d76fce46803d38b176395f66dd109520af47d58` |
| `verification/fixtures/studio/benchmark-report-malformed.json` | `d85f66c470424c3b092d5196eb77980af502640bce27ff07543db774d6ef174c` |
| `verification/fixtures/studio/benchmark-report-valid.json` | `f56ebfadfa74c60ef3943eabf51d9f458e5f3a9d77f8e6c398441f28653ba6c1` |
| `verification/fixtures/studio/experience-report-malformed.json` | `40987986989774664568d85ce27e84528e264a3f353ebdc6a758a63d8dd5d96a` |
| `verification/fixtures/studio/experience-report-valid.json` | `82073d04c0efd71599c9ccaf53c3f736537fd32aa7185e064483a498476381a6` |
| `verification/fixtures/studio/inventory-v2-malformed.json` | `984ac125ad7ed9d72783265c9d44abcbad039ee392b0fbe63b686a8d76d2cfac` |
| `verification/fixtures/studio/inventory-v2-unknowns.json` | `2e6baaa35c720abe54150544f6812a9c47d3da1d2e54e7c82f0e7ad0443da71c` |
| `verification/fixtures/studio/inventory-v2-valid.json` | `6049d535cbe91e073cd79e5799af6fddfb83e046ee09ea546bbf526c3014c68a` |
| `verification/fixtures/studio/recovery-plan-malformed.json` | `5983336af6db93de0df30ec2f5d13946e14771b799b91463717fc98abd860aa8` |
| `verification/fixtures/studio/recovery-plan-valid.json` | `234da69acc68ada555f446fb0a034ee41d2b70c9e04d1dcee3bc5ce58a183227` |
| `verification/fixtures/studio/resource-report-malformed.json` | `751325038667dcb4371b55b9ebd9879d0087c1fe924fb5ce89c3e5582c3c1f63` |
| `verification/fixtures/studio/resource-report-valid.json` | `4a1364da6596161ef9d4e04524b3c3786efe95982cae27ce7c3d168df95967e6` |
| `verification/fixtures/studio/review-plan-malformed.json` | `de8cf753ebf177ba25abe7cfb4737ec16c04f478a180ba8df267118e952a6c6c` |
| `verification/fixtures/studio/review-plan-valid.json` | `be49f1c2d3d6e538f87d97d1c42f4dc90361d626cb02dd31a51ddac6e4bb583d` |
| `verification/fixtures/studio/worker-outcome-cancelled.json` | `f79671b6ff24416a20f312d4b60cf95f5a4b8e0eaf68e3f027242c1191522ecd` |
| `verification/fixtures/studio/worker-outcome-completed.json` | `33bd90e5b2089cce9c7d89fd8949fdb4c400e3955a833250b101b15efb780908` |
| `verification/fixtures/studio/worker-outcome-failed.json` | `66041fa2c95f0fea48dcb8bcdf581d39386a8b79a70f08e50957fee345d5caa3` |
| `verification/fixtures/studio/worker-outcome-mismatch.json` | `1aa4011c6c3c428d39ddc4e7590e0b7022bcd2aa7c95cc621eed44698a40643f` |

**Not covered:** the 3 captured core outputs in section 3.6 (`graph-plan-captured.json`, `bundle-graph-captured.json`, `adapter-registry-captured.json`). They are generated from Akshay's `schemas/` inputs, so they stay `not confirmed` until he confirms those inputs. Akshay's and Rudraraj's fixtures also remain open.
