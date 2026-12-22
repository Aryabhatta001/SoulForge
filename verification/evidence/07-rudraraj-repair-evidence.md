# Repair evidence and stopping rule proposal — Rudraraj (`@Rudrarajsinh-Rana`)

- Commit: `bcf844a`
- Python runtime: `py -3.12` (`Python 3.12.10`)
- Fixtures: `verification/fixtures/swap_args.py` (supported) and `verification/fixtures/keyword_arg.py` (rejected)

## 1. Regression results

### Supported case: `verification/fixtures/swap_args.py` (`job_id: "swap-args"`)

- **Expected before translation:** `def swap(first, second): return second + first` called as `print(swap("alpha", "beta"))` on line 6 → stdout `"betaalpha\n"`, stderr `""`, exit code `0`, evidence `[{"line": 6, "stdout": "betaalpha\n"}]`.
- **Actual (`worker.py` `import` → `analyze` → `draft`):**
  - Exit codes: `import=0`, `analyze=0`, `draft=0`.
  - `draft/contract.json`: `stdout: "betaalpha\n"`, `stderr: ""`, `exit_code: 0`, `evidence: [{"line": 6, "stdout": "betaalpha\n"}]`.
- **Result:** PASS.

### Rejected case: `verification/fixtures/keyword_arg.py` (`job_id: "keyword-arg"`)

- **Expected before translation:** `print(swap(first="alpha", second="beta"))` on line 6 uses keyword arguments, which are outside the supported translation subset → must be rejected with a `line 6:` diagnostic and must not create a `draft` folder.
- **Actual (`worker.py` `import` → `analyze` → `draft`):**
  - Exit codes: `import=0`, `analyze=0`, `draft=1`.
  - `draft` stderr: `'line 6: wrong arguments'`.
  - `artifacts/job-keyword-arg/draft` exists: `False`.
- **Result:** PASS (unsupported call is never reported as a successful translation).

## 2. Proposed stopping rule for repeated diagnostics (for Akshay to review)

When bounded compile/translation repair is later integrated into the core runtime, stop repair immediately and preserve the last committed state (never promoting partial output) if **any** of the following holds:

1. **Duplicate diagnostic fingerprint:** the same `(diagnostic_code, line, normalized_message)` occurs **2 times** across consecutive attempts (or **2 times total** within the same job run) — indicates the patch loop is not making progress.
2. **Non-repairable / out-of-subset rejection:** the diagnostic is an explicit unsupported-construct rejection (e.g. keyword arguments, `SyntaxWarning` escape, missing approval, tampered input) — stop after **1** attempt; do not retry automatically.
3. **Attempt budget exhausted:** committed `Started` count for the action reaches the configured `max_attempts` (e.g. matching Akshay's `attempt-plan` inspection).
4. **Residual or unknown process state:** a writer lock remains, or no terminal process proof is observed — hold the lock/artifacts and escalate to human review rather than retrying.

On any stop: record the failure with a bounded diagnostic summary (no raw worker output leakage), retain the last committed state and existing artifacts, and report the exact stop reason (`repeated_diagnostic`, `unsupported_construct`, `budget_exhausted`, or `unverified_termination`) so the user can review and open a fresh job if needed.
