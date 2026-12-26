# Python 3.13 verification record — Rudraraj (`@Rudrarajsinh-Rana`)

- **Date:** 2026-12-26
- **Commit:** `f604c10` (`main`, plus `TODO.md` sync)
- **Python runtime:** `Python 3.13.17` (`py -3.13 --version`)
- **Disposition:** **HOLD** (closes the local Python 3.13 / `test_cli.py` blocker; live Docker and team release review remain open).

## Results on Python 3.13.17

| Command | Exit | Result |
| --- | --- | --- |
| `py -3.13 --version` | `0` | `Python 3.13.17` |
| `py -3.13 -I verification/test_cli.py` | `0` | **10 run, 9 passed, 1 skipped** (Docker opt-in `SOULFORGE_CONTAINER_TEST`) in `4.798s` |
| `py -3.13 -I verification/run_python_checks.py` | `0` | **26/26 standalone Python suites passed** in `12.78s` |
| `cargo test --workspace --locked -- --ignored` | `0` | **4/4 passed** (`static_retry`: 1 passed in `0.45s`; `worker_capture`: 3 passed in `65.05s`) |

## Full `run_python_checks.py` output

```text
Python: 3.13.17
Running 26 standalone suites (excluding: test_cli.py)
  [PASS] test_adapter_fixtures.py (0.249s)
  [PASS] test_binary_metadata.py (0.202s)
  [PASS] test_compatibility.py (0.170s)
  [PASS] test_cpp_inventory.py (0.174s)
  [PASS] test_dependencies.py (0.450s)
  [PASS] test_desktop_fixtures.py (0.326s)
  [PASS] test_desktop_inventory.py (0.326s)
  [PASS] test_experience.py (0.210s)
  [PASS] test_experiments.py (0.223s)
  [PASS] test_hardware_spec.py (0.216s)
  [PASS] test_hybrid.py (0.203s)
  [PASS] test_inventory.py (0.876s)
  [PASS] test_jvm_dotnet_inventory.py (0.124s)
  [PASS] test_multifile.py (0.211s)
  [PASS] test_multifile_fixtures.py (0.142s)
  [PASS] test_node_inventory.py (0.127s)
  [PASS] test_pipeline.py (1.108s)
  [PASS] test_profiling.py (0.211s)
  [PASS] test_providers.py (0.196s)
  [PASS] test_repair.py (0.216s)
  [PASS] test_runtime_traces.py (0.182s)
  [PASS] test_service_audit.py (0.155s)
  [PASS] test_ui_inventory.py (0.160s)
  [PASS] test_ui_verify.py (0.142s)
  [PASS] test_worker.py (6.027s)
  [PASS] test_workflow.py (0.153s)

Summary: 26/26 suites passed in 12.78s
```

## Remaining open items

1. Run live Docker verification (`$env:SOULFORGE_CONTAINER_TEST = "1"` for `test_pipeline.py` and `test_cli.py`).
2. Complete measured runtime pilots (`0.2.1`, `0.5.2`), personal provenance sign-off in `09-rudraraj-fixture-provenance-and-v2-response.md`, and Akshay/Rehan joint release review (`1.0`).
