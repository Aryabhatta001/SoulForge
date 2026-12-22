# Proposed AppSpec v1 and core planning

The revised team guide calls for a shared AppSpec, human approval and Akshay's
Rust reconstruction plan. This **draft**, single-source Python-to-Rust-CLI
slice allows Rudra to propose behavior IDs, inputs, outputs, errors, side
effects, source line evidence, test IDs, unknowns and logical modules.
Rehan can display the same fixture and its unknowns. Module names are only
logical labels, not filesystem paths, generated code, or Rust syntax promises.

```powershell
soulforge validate schemas/app-spec.json --kind app-spec --json
# demo must already have committed analysis/IR for the exact shipped greeting
soulforge spec-plan demo schemas/app-spec.json
```

The typed reader enforces bounds, stable unique IDs and exactly one assignment
for each behavior. The planner checks the committed source identity and evidence
line range, hashes the exact proposed spec, rejects unfinished/locked jobs, and
checks repeated observations for changes. It says `authority: none` and emits
only planned module labels, behavior assignments, counts and fingerprints.
It is not atomic and establishes neither behavioral correctness nor approval.
Unknowns remain explicit, and no dependency resolution, code generation,
patch application, file assembly, worker launch or transition occurs.

This does not replace existing behavior v1 or inventory v1/v2 contracts.
Actual approved AppSpec, Rust scaffold/assembly and lock evidence still need
Rudra/Rehan agreement, fixture permissions, explicit human approval tied to
the exact spec/source hashes and stage acceptance. Review the shared
[schema](../schemas/app-spec.schema.json) and [ordinary fixture](../schemas/app-spec.json)
before connecting producer or Studio. Run only the local Rust CLI fixtures with
`cargo test --offline --locked -p soulforge --test spec_plan`.
