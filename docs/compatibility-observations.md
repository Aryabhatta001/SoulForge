# Deterministic compatibility observations (V0.3.1 foundation)

`compare-observations EVIDENCE.json` compares a bounded v1 pair of supplied
expected/candidate observations with exactly matching invocation SHA-256.
Each observation supplies exit code, stdout, stderr and logical output-file
labels/hashes. Supported stdout modes:
- `utf8_exact`: exact text, whitespace and newline preserved.
- `json_value`: strict JSON object-key order independent, array order and
  integer/string/bool/null values exact; duplicate object keys rejected.
  Fractional/exponent/out-of-range integers are deliberately not in this
  supported subset to avoid rounding-based equivalence claims.

Stderr and exit are always exact. CSV/text/JSON file labels have exact
reported hashes only (no CSV normalization or actual file reads). The report
contains mismatch categories and evidence hash, not raw output; mismatch
returns exit 1 rather than silently passing. No application or runner is
opened, no invocation is attested, and the supplied expected case is not
automatically approved. Rehan's independent original/candidate execution,
approved test cases, broader adapters and compatibility semantics remain
required. The local CLI fixtures use synthetic supplied observations.
