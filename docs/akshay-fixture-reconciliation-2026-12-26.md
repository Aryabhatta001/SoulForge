# Akshay fixture provenance reconciliation (26 December 2026)

Local review branch, merged main `a0a4561`. **18/18 current file SHA-256 values
match** the exact owner-confirmed list in
[the 23 December permission receipt](approved-greeting-parity-2026-12-23.md).
The owner chose "Confirm provenance + approve test" for those files on
23 December; execution permission was narrower (exact two-file greeting only).
This is owner-reported project authorship and Apache 2.0 permission for these
exact bytes, not an independent origin investigation. No fresh permission or
release approval is inferred. Rehan's older register is preserved as historical
evidence; its Akshay rows need reconciliation against this newer receipt.

| Path | Confirmed and rechecked SHA-256 |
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

The three captured Studio core outputs have separate derivation records in
`verification/fixtures/README.md`, section 3.6. Rehan should reconcile those
with the approved inputs and recorded producer command; no claim is made here
about capture integrity beyond his existing record. Rudraraj's fixture
confirmation, shared contract acceptance, third-party dependencies and
actual release gate still need their own evidence.
