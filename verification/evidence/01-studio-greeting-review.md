# Studio Greeting Viewer Review

- **Date:** 2026-12-22
- **Commit:** `e87733f` (`main`, clean working tree at start of check)
- **Author:** Rehan (`@Rehan-503`)
- **Reviewer:** pending

## Commands run

```bash
node --version
git rev-parse --short HEAD
git status --short
node verification/studio.cjs
python3 verification/greeting.py | od -c
nl -ba verification/greeting.py
sha256sum verification/greeting.py
python3 -c 'import subprocess, json; r = subprocess.run(["python3", "verification/greeting.py"], capture_output=True); print(json.dumps({"stdout": r.stdout.decode(), "stderr": r.stderr.decode(), "returncode": r.returncode}))'
node /tmp/studio_greeting_capture.cjs
```

### Preflight & test output

- Node version: `v26.15.1`
- Commit: `e87733f`
- `git status --short`: clean (no output)
- `node verification/studio.cjs`:
  ```text
  Studio job, inventory, invalid input, contract, verification, IR, project and events checks passed
  ```

### Fixture ground truth (`verification/greeting.py`)

```text
     1	def greet(name):
     2	    return f"Hello, {name}!"
     3	
     4	
     5	if __name__ == "__main__":
     6	    print(greet("SoulForge"))
```

- `python3 verification/greeting.py | od -c`:
  ```text
  0000000   H   e   l   l   o   ,       S   o   u   l   F   o   r   g   e
  0000020   !  \n
  0000022
  ```
- Subprocess check:
  ```json
  {"stdout": "Hello, SoulForge!\n", "stderr": "", "returncode": 0}
  ```
- `sha256sum verification/greeting.py`:
  ```text
  03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5  verification/greeting.py
  ```

## Expected vs. Observed

Expected values are derived from `verification/greeting.py` and its execution output, then compared against `schemas/contract.json` and the exact text displayed by `studio/index.html`.

| Field | Expected (from `greeting.py`) | In `schemas/contract.json` | Observed in Studio | Result |
| --- | --- | --- | --- | --- |
| `stdout` | `"Hello, SoulForge!\n"` (with trailing `\n`) | `"Hello, SoulForge!\n"` | `"Hello, SoulForge!\n"` (shown as literal `\n`) | Match |
| `stderr` | `""` (empty) | `""` | Not displayed | **Gap** |
| `exit_code` | `0` | `0` | `Exit code  0` | Match |
| `evidence[0].line` | `6` (`print(greet("SoulForge"))`) | `6` | `6  "Hello, SoulForge!\n"` | Match |
| `evidence[0].stdout` | `"Hello, SoulForge!\n"` | `"Hello, SoulForge!\n"` | `6  "Hello, SoulForge!\n"` | Match |
| `source_sha256` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | `03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5` | Match |
| `target` | — (contract metadata) | `"linux-utf8"` | Not displayed | **Gap** |
| `version` | — (contract metadata) | `"1"` | Checked, not displayed | **Gap** |
| `rust_sha256` | — (not recomputed in this check) | `66bbf497585cdb4ea48d4930b337697adb6c3fe13b46939eaebcce29fe0ca960` | `66bbf497585cdb4ea48d4930b337697adb6c3fe13b46939eaebcce29fe0ca960` | Displayed only |

## Studio text capture (`/tmp/studio_greeting_capture.cjs`)

Rendered `schemas/contract.json` through the `<script>` of `studio/index.html` using Node's `vm.runInNewContext` with the same mock DOM approach as `verification/studio.cjs`.

```text
STATUS: Draft contract / Review before approving
PRE_HIDDEN: false
SECTION_HIDDEN: true
PRE_TEXT_START
Expected stdout
"Hello, SoulForge!\n"
Exit code  0

Source lines
6  "Hello, SoulForge!\n"

Source SHA-256
03205cda70fd2dc5ce086e76d6c70c79ecfc992a9a06ca9d2f11b43f711a75d5
Rust SHA-256
66bbf497585cdb4ea48d4930b337697adb6c3fe13b46939eaebcce29fe0ca960
PRE_TEXT_END
```

## Gaps and limitations

1. **Missing display fields:** Studio does not display `stderr`, `target`, or contract `version` when viewing a behavior contract.
2. **Looser client validation:** The behavior-contract branch in `studio/index.html` only checks `version === "1"`, `typeof stdout === "string"`, and `Array.isArray(evidence)`. It does not enforce `target === "linux-utf8"`, `stderr === ""`, `exit_code === 0`, non-empty `evidence` with positive integer `line`, or concatenated `evidence` stdout matching `stdout` (all enforced by `crates/core/src/contracts.rs`).
3. **`rust_sha256` not independently verified here:** This review only checked the greeting Python fixture and contract display; it did not regenerate the Rust draft.
4. **No browser screenshot captured:** Output was captured via the Node VM/DOM harness. Open `studio/index.html` in a browser and select `schemas/contract.json` if a visual screenshot is needed.
5. This is a local component review, not a release approval.
