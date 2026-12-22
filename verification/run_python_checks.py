"""Run all standalone Python verification suites cleanly (excludes test_cli.py by default)."""
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
VERIFICATION = ROOT / "verification"
EXCLUDED = {"test_cli.py"}


def main() -> int:
    suites = sorted(
        path for path in VERIFICATION.glob("test_*.py")
        if path.name not in EXCLUDED
    )
    if not suites:
        print("No Python test suites found.", file=sys.stderr)
        return 1

    print(f"Python: {sys.version.split()[0]}")
    print(f"Running {len(suites)} standalone suites (excluding: {', '.join(sorted(EXCLUDED))})")
    failed = []
    start_all = time.monotonic()

    for suite in suites:
        t0 = time.monotonic()
        res = subprocess.run(
            [sys.executable, "-I", str(suite)],
            cwd=ROOT,
            capture_output=True,
            text=True,
            encoding="utf-8",
        )
        elapsed = time.monotonic() - t0
        status = "PASS" if res.returncode == 0 else "FAIL"
        print(f"  [{status}] {suite.name} ({elapsed:.3f}s)")
        if res.returncode != 0:
            failed.append((suite.name, res.stderr or res.stdout))

    total = time.monotonic() - start_all
    print(f"\nSummary: {len(suites) - len(failed)}/{len(suites)} suites passed in {total:.2f}s")
    if failed:
        for name, detail in failed:
            print(f"\n--- {name} ---\n{detail}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
