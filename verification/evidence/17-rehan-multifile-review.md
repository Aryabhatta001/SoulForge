# Multi-file Python review (v0.2)

- **Date:** 2026-12-26
- **Base commit:** `f918c2836f366e6ba4f65b7996b41329201a1122` (`main`), plus uncommitted changes to `studio/index.html`, `verification/studio.cjs`, `verification/studio_live.cjs`, the new `verification/test_multifile_independent.py`, and the captured fixtures listed in `verification/fixtures/README.md` section 3.6
- **Owner:** Rehan (`@Rehan-503`). **Reviewer:** pending
- **Disposition:** the Studio views are complete and the independent checks are done. **The v0.2 gate is not met.** No general multi-file translator exists, so only one multi-file fixture (the bundle greeting) has a Rust build to compare against. The required JSON/CSV and filesystem categories have no fixtures. The gate stays **HOLD**.

Environment: Arch Linux x86_64, Node 22.23.2, Python 3.13.17 (host), Docker 29.10.2 with `python:3.13-slim` (Python 3.13.18) and `rust:1.90-slim`.

## 1. Studio views (read-only, `authority: none`)

| View | Source | What it shows |
| --- | --- | --- |
| Dependency graph | `soulforge graph-plan` output, or the `bundle-graph` wrapper | Whether a source bundle is bound; graph SHA-256; entry module; dependency order, or `none (CYCLE …)`; allowlist matches labelled "label match only, not legal approval"; unmatched dependencies as `BLOCKED`; unresolved imports as `UNKNOWN`; every blocker; module table (id, relative path, source SHA-256) |
| Adapter registry | `soulforge adapter-registry` | Each adapter as `NARROW PREVIEW` / `FIXTURE ASSEMBLY ONLY` / `UNSUPPORTED` with its declared scope, labelled "not a support or compatibility claim" |

Validation rejects these inputs:

- a cycle blocker that disagrees with `dependency_order`, or an order that doesn't cover every module
- blockers that disagree with the unmatched dependencies or unresolved imports
- a missing review blocker, an unknown blocker, or any non-`none` authority
- duplicate module IDs, an entry module that isn't in the module list, `..` or absolute paths, and extra fields
- a bound wrapper whose plan still says the bundle is unverified
- an unknown adapter status

**Not shown, by decision:** Rudraraj's `intelligence/multifile.py` report. Each of its modules embeds inventory v2, which Studio rejects until that contract is approved (evidence 08). Showing it here would bypass that decision.

**Source browser:** Studio lists the module paths and hashes from core output. It does not display source text, because no core output carries source bytes. A real source browser needs either a core command that returns bounded source text or an agreed decision for Studio to read the bundle files directly.

## 2. Checks

| Command | Result |
| --- | --- |
| `node verification/studio.cjs` | pass. New checks cover the captured graph plan, a cycle variant, the bundle-graph wrapper, the adapter registry, and 12 malformed variants (all rejected) |
| Mutation in temp copies: drop the review-blocker check, drop the `..` path check, cycle text weakened, adapter labels changed to `SUPPORTED` | all 4 detected |
| `node verification/studio_live.cjs` | 33 passed. Adds a real `graph-plan` on the shared example and a cyclic graph, a real `bundle-import` then `bundle-graph`, a tampered copied source being refused (Studio shows no graph), and the real `adapter-registry` |
| `SOULFORGE_CONTAINER_TEST=1 node verification/studio_live.cjs` | 43 passed |
| `python3 -I verification/test_multifile_independent.py` | 5 OK, plus 1 expected failure (see section 4) |
| `python3 -I verification/run_python_checks.py` | 28/28 |

## 3. Original against Rust: bundle greeting (the only multi-file case with a Rust build)

All of this ran in a disposable workspace using the real CLI:

1. `bundle-import`, `bundle-status`, `bundle-graph`
2. `bundle-assemble-greeting --approve`, `bundle-candidate-status`
3. `bundle-package-plan` / `bundle-package --approve`, `bundle-package-status`
4. `fixture-plan` (plan `7c5edd55…a5d7`)
5. `verify-fixture --approve`: it refuses without `--approve` (exit 2), then returns `fixture_output_matched`, with stdout `a4f65dc0…efe9`, exit 0, image `sha256:7fa728f3…`
6. `fixture-status`

The core runner does **not** execute the original Python, so I ran it separately on the packaged source files (`greetings.py` `aeefca17…1d54`, `main.py` `686de70c…c3b3`):

- **Sandbox:** `python:3.13-slim`, `--network none --read-only --tmpfs /tmp --cap-drop ALL --security-opt no-new-privileges --pids-limit 64 --memory 768m --cpus 1 -u 65534:65534`, with the source mounted read-only.
- **Command:** `python -B -S -E main.py`, the same invocation as Akshay's approved parity run.
- **Result, 3 of 3 runs:** exit 0, stdout `a4f65dc0…efe9`, empty stderr. **This matches the Rust output.**

Running it with `python -I` instead fails with `ModuleNotFoundError: No module named 'greetings'`. Since Python 3.11, `-I` also stops the script's own directory from being added to the import path. Whoever runs a multi-file original must not use `-I`.

## 4. Independent check of the five fixtures in `verification/fixtures/multifile/`

`verification/test_multifile_independent.py` contains a separate oracle, which resolves imports against each fixture's own file tree using only `ast` and `sys.stdlib_module_names`. Results:

| Fixture | Oracle files / packages | Oracle local edges | Cycles | Third-party | Unresolved | Dynamic | Agrees with analyzer graph |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `basic_pkg` | 3 / `pkg` | `main → pkg.fmt` | none | none | none | none | yes |
| `relative_nested` | 4 / `app`, `app.sub` | `app.sub.view → app.common` | none | none | none | none | yes |
| `cycle_pkg` | 2 / none | `a → b`, `b → a` | `[a, b]` | none | none | none | yes |
| `unsupported_third_party` | 1 / none | none | none | `client → requests` | none | none | yes |
| `dynamic_and_escape` | 1 / none | none | none | none | `loader: ..` | `loader` line 6 | yes |

**Defect found (handoff to Rudraraj):** in `basic_pkg`, the analyzer's per-module inventory v2 for `main.py` classifies the local import `pkg.fmt` as `third_party`, and adds `unknowns: "third-party call not analyzed (pkg.fmt.format_name)"`. Its own graph classifies the same edge as `local`. The cause appears to be that `intelligence/inventory.py` `_classify_module` only knows `stdlib`, relative imports and `third_party`, with no project-local context. The test records this as `expectedFailure`; remove that once it's fixed.

### Original behavior (sandbox as in section 3, `python -B -S -E`, read-only mount)

| Fixture | Observation command | Exit | Stdout | Last stderr line |
| --- | --- | --- | --- | --- |
| `basic_pkg` | `main.py` | 0 | `Hello, SoulForge!` (`a4f65dc0…`) | — |
| `relative_nested` | `-c 'from app.sub.view import render; print(render("ok"))'` | 0 | `[info] ok` (`eb8bf3aa…`) | — |
| `cycle_pkg` | `-c 'import a; a.alpha()'` | 1 | empty | `RecursionError: maximum recursion depth exceeded` |
| `unsupported_third_party` | `-c 'import client'` | 1 | empty | `ModuleNotFoundError: No module named 'requests'` |
| `dynamic_and_escape` | `-c 'import loader'` | 1 | empty | `ImportError: attempted relative import with no known parent package` |

I chose these observation commands; the fixtures don't define expected behavior. Source hashes are in `verification/fixtures/multifile/` (for example `main.py` `9935a245…`, `view.py` `6704ff22…`).

## 5. Gate status: five licensed fixtures across three categories pass the required cases

| Requirement | Status |
| --- | --- |
| Five fixtures | 5 exist (Rudraraj); licence awaits `@Rudrarajsinh-Rana` confirmation (their README) |
| Three categories incl. JSON/CSV, filesystem, errors | **only errors** (cycle, third-party, escape). There is no JSON/CSV or filesystem fixture |
| Original against Rust | **BLOCKED.** The core assembles only the exact two-module greeting, and no Rust exists for any of the 5 fixtures |
| Unsupported dependencies reported | yes: `requests` and the unresolved `..`, confirmed independently |
| Dependency graph, source browser, unknown-feature review | graph and unknowns in Studio from core output; source text not available (section 1) |

## Handoffs

- **Rudraraj:** fix the per-module classification of local imports (section 4). Confirm the fixture licence, and add JSON/CSV and filesystem fixtures together with their expected behavior.
- **Akshay:** a general multi-file draft/verify path, or an agreed next exact fixture. Optionally include the import edges in the `graph-plan` output, so Studio can draw edges instead of only an order. Decide whether a bounded source-text command should exist for the source browser.
- **All three:** decide whether Studio may show the `multifile.py` report once inventory v2 is approved.
