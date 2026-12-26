# Native status diagnostic (v1, core producer)

`status JOB --json` retains the exact existing `Project` JSON on successful
inspection and exits 0. On an inspection failure it exits 1, retains the
existing stderr explanation, and writes exactly one diagnostic object to stdout:

```json
{"version":"1","kind":"status_diagnostic","valid":false,"diagnostics":[{"code":"source_changed","message":"Imported source changed; use a fresh job ID."}]}
```

Codes: `source_changed`, `artifact_changed`, `required_input_missing`,
`permission_denied`, `invalid_job_data`, `inspection_failed`. The latter
categories are conservative and do not imply a particular file or cause.
The diagnostic contains no job state, revision, supplied path, source bytes,
artifact contents, or raw OS error text. CLI usage failures are unchanged.
The diagnostic is not a Project, repair request, permission, or recovery proof.
Inspection is read-only and does not unlock, start, or promote a job.

Rehan's consumer should dispatch exact `kind` and version first, display the
bounded message without presenting a project or actions, and reject malformed
or unknown kinds. Keep historical v1 Project fixtures unchanged. This consumer
change and actual browser check remain separate Rehan-owned work.
