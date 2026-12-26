# Multi-file Python fixtures (roadmap 0.2)

Team-written fixtures created specifically for SoulForge with no external source
code. License terms: Apache License 2.0 (subject to contributor confirmation by
`@Rudrarajsinh-Rana`).

| Fixture | Category | Expected result |
| --- | --- | --- |
| `basic_pkg/` | Package + local import | 3 files, 1 package (`pkg`), 1 local edge (`main` → `pkg.fmt`), 0 cycles, 0 unsupported deps |
| `relative_nested/` | Nested relative import | 4 files, 2 packages (`app`, `app.sub`), 1 local edge (`app.sub.view` → `app.common`), 0 cycles, 0 unsupported deps |
| `cycle_pkg/` | Cyclic dependency | 2 files, 1 cycle (`["a", "b"]`), 0 unsupported deps |
| `unsupported_third_party/` | Unsupported third-party | 1 file, `requests` flagged in `unsupported_dependencies` and `unknowns` |
| `dynamic_and_escape/` | Dynamic + unresolved escape | 1 file, `..` flagged as `unresolved`, `importlib.import_module` flagged in `dynamic_imports` and `unknowns` |
