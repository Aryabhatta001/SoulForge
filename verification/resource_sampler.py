"""Matched process-tree resource sampler for a verified SoulForge job (Linux only).

Runs the original Python program and a candidate native binary under the same
host settings, in alternating order, and polls /proc for the whole process tree
(root plus every descendant). It writes raw, full-resolution measurements and,
only when every run can be represented without dropping data, the native
``resource-report`` v1 evidence file.

Nothing here approves, records or compares results. The output is evidence for
human review; `soulforge resource-report` and `record-resource` stay separate.

Example:
    python3 -I verification/resource_sampler.py --workspace ws --job greet \
        --soulforge target/debug/soulforge --candidate path/to/binary \
        --raw-out raw.json --core-out evidence.json
"""

import argparse
import hashlib
import json
import os
import platform
import subprocess
import sys
import threading
import time
import uuid
from datetime import datetime, timezone
from pathlib import Path

SAMPLER_VERSION = "rehan-proc-sampler/1"
PAGE = os.sysconf("SC_PAGE_SIZE")
TICK_MS = 1000 / os.sysconf("SC_CLK_TCK")


def sha256_file(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def sha256_json(value):
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def descendants(pid):
    """Return pid and every live descendant using /proc/<pid>/task/*/children."""
    found, stack = [], [pid]
    while stack:
        current = stack.pop()
        found.append(current)
        try:
            tasks = os.listdir(f"/proc/{current}/task")
        except OSError:
            continue
        for task in tasks:
            try:
                kids = Path(f"/proc/{current}/task/{task}/children").read_text().split()
            except OSError:
                continue
            stack.extend(int(k) for k in kids)
    return found


def read_process(pid, root):
    """Return (rss, private, cpu_ticks) for one process, or None if it is gone."""
    try:
        stat = Path(f"/proc/{pid}/stat").read_text()
        rollup = Path(f"/proc/{pid}/smaps_rollup").read_text()
    except OSError:
        return None
    fields = stat[stat.rindex(")") + 2:].split()
    # utime, stime, plus reaped-children time for the root only so exited
    # helpers stay counted without double counting live descendants.
    ticks = int(fields[11]) + int(fields[12])
    if pid == root:
        ticks += int(fields[13]) + int(fields[14])
    values = {}
    for line in rollup.splitlines()[1:]:
        parts = line.split()
        if len(parts) >= 3 and parts[2] == "kB":
            values[parts[0].rstrip(":")] = int(parts[1]) * 1024
    if "Rss" not in values:
        return None  # zombie or kernel thread: no memory view
    private = values.get("Private_Clean", 0) + values.get("Private_Dirty", 0) + values.get("Private_Hugetlb", 0)
    return values["Rss"], private, ticks


def evict(paths):
    """Best-effort page-cache eviction of the program's own files (no root)."""
    for path in paths:
        try:
            fd = os.open(path, os.O_RDONLY)
        except OSError:
            continue
        try:
            os.posix_fadvise(fd, 0, 0, os.POSIX_FADV_DONTNEED)
        finally:
            os.close(fd)


def run_once(argv, cwd, expected_stdout_sha256):
    spawn = time.perf_counter_ns()
    proc = subprocess.Popen(argv, cwd=cwd, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=subprocess.DEVNULL)
    # Popen returns after exec succeeded, so time zero is "program exists".
    started = time.perf_counter_ns()
    first_byte = []
    chunks = []

    def reader():
        while True:
            data = proc.stdout.read1(65536)
            if not data:
                return
            if not first_byte:
                first_byte.append(time.perf_counter_ns())
            chunks.append(data)

    thread = threading.Thread(target=reader)
    thread.start()
    polls = []
    while True:
        now = time.perf_counter_ns()
        procs = 0
        rss = private = ticks = 0
        for pid in descendants(proc.pid):
            seen = read_process(pid, proc.pid)
            if seen:
                procs += 1
                rss += seen[0]
                private += seen[1]
                ticks += seen[2]
        if procs == 0:
            break
        polls.append({"t_us": (now - started) // 1000, "processes": procs, "rss_bytes": rss,
                      "private_bytes": private, "cpu_ticks": ticks})
    _, status, usage = os.wait4(proc.pid, 0)
    ended = time.perf_counter_ns()
    thread.join()
    proc.returncode = os.waitstatus_to_exitcode(status)
    stdout = b"".join(chunks)
    stdout_sha256 = hashlib.sha256(stdout).hexdigest()
    return {
        "spawn_us": (started - spawn) // 1000,
        "wall_us": (ended - started) // 1000,
        "startup_us": (first_byte[0] - started) // 1000 if first_byte else None,
        "exit_code": proc.returncode,
        "stdout_sha256": stdout_sha256,
        "stdout_match": stdout_sha256 == expected_stdout_sha256,
        # wait4 rusage includes the forked sampler image before exec: CPU is a
        # close upper bound; maxrss reflects the sampler, not the program.
        "rusage_including_pre_exec_fork": {
            "utime_us": round(usage.ru_utime * 1e6),
            "stime_us": round(usage.ru_stime * 1e6),
            "maxrss_bytes_not_program_memory": usage.ru_maxrss * 1024,
        },
        "polls": polls,
    }


def to_core_run(run):
    """Convert one raw run to resource-report v1, or return a reason it cannot be."""
    if run["startup_us"] is None:
        return None, "no stdout byte observed, startup undefined"
    buckets = {}
    for poll in run["polls"]:
        ms = poll["t_us"] // 1000
        b = buckets.setdefault(ms, {"elapsed_ms": ms, "private_bytes": 0, "working_set_bytes": 0,
                                    "cpu_ticks": 0, "process_count": 0})
        b["private_bytes"] = max(b["private_bytes"], poll["private_bytes"])
        b["working_set_bytes"] = max(b["working_set_bytes"], poll["rss_bytes"])
        b["process_count"] = max(b["process_count"], poll["processes"])
        b["cpu_ticks"] = max(b["cpu_ticks"], poll["cpu_ticks"])
    ordered = [buckets[k] for k in sorted(buckets)]
    if len(ordered) < 2:
        return None, f"only {len(ordered)} distinct live millisecond(s) sampled; v1 needs 2"
    if ordered[0]["elapsed_ms"] != 0:
        return None, "first live sample later than 1 ms"
    startup_ms = max(1, run["startup_us"] // 1000)  # floor; v1 requires >= 1
    if ordered[-1]["elapsed_ms"] < startup_ms:
        return None, f"last live sample at {ordered[-1]['elapsed_ms']} ms precedes startup {startup_ms} ms"
    base = ordered[0]["cpu_ticks"]
    samples = []
    for b in ordered:
        if b["cpu_ticks"] < base:
            return None, "process-tree CPU decreased between samples"
        samples.append({"elapsed_ms": b["elapsed_ms"], "private_bytes": b["private_bytes"],
                        "working_set_bytes": b["working_set_bytes"],
                        "cpu_ms": round((b["cpu_ticks"] - base) * TICK_MS),
                        "process_count": b["process_count"]})
        if len(samples) > 1 and samples[-1]["cpu_ms"] < samples[-2]["cpu_ms"]:
            return None, "process-tree CPU decreased between samples"
    return {"startup_ms": startup_ms, "samples": samples}, None


def host_context():
    def read(path):
        try:
            return Path(path).read_text().strip()
        except OSError:
            return "unavailable"
    cpu = "unknown"
    for line in read("/proc/cpuinfo").splitlines():
        if line.startswith("model name"):
            cpu = line.split(":", 1)[1].strip()
            break
    mem = next((l.split()[1] + " kB" for l in read("/proc/meminfo").splitlines() if l.startswith("MemTotal")), "unknown")
    return {
        "os": f"{platform.system()} {platform.release()} {platform.machine()}",
        "cpu": cpu,
        "logical_cpus": os.cpu_count(),
        "mem_total": mem,
        "platform_profile": read("/sys/firmware/acpi/platform_profile"),
        "cpu0_governor": read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"),
        "page_size": PAGE,
        "clock_tick_ms": TICK_MS,
    }


def main():
    if not sys.platform.startswith("linux"):
        print("resource_sampler.py supports Linux /proc only; no evidence written", file=sys.stderr)
        return 2
    parser = argparse.ArgumentParser()
    parser.add_argument("--workspace", type=Path, required=True)
    parser.add_argument("--job", required=True)
    parser.add_argument("--soulforge", type=Path, required=True)
    parser.add_argument("--python", type=Path, default=Path(sys.executable))
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--toolchain-id", required=True)
    parser.add_argument("--warm", type=int, default=5)
    parser.add_argument("--cold", type=int, default=5)
    parser.add_argument("--raw-out", type=Path, required=True)
    parser.add_argument("--core-out", type=Path)
    args = parser.parse_args()
    if not (3 <= args.warm <= 20 and 3 <= args.cold <= 20):
        parser.error("--warm and --cold must each be 3-20")
    for out in (args.raw_out, args.core_out):
        if out and out.exists():
            parser.error(f"{out} exists; refusing to overwrite evidence")

    status = subprocess.run([str(args.soulforge), "status", args.job, "--json", "--workspace", str(args.workspace)],
                            capture_output=True, text=True)
    if status.returncode != 0:
        print("job status failed: " + status.stderr.strip(), file=sys.stderr)
        return 1
    job = json.loads(status.stdout)
    verification = job.get("verification")
    if not verification or job.get("active_action") is not None:
        print("job must have committed verification and no unfinished action", file=sys.stderr)
        return 1
    rust = next((a for a in job["artifacts"] if a["kind"] == "rust"), None)
    source = (args.workspace / "projects" / f"job-{args.job}" / "source.py").resolve()
    if sha256_file(source) != job["source"]["sha256"]:
        print("source bytes do not match the committed job", file=sys.stderr)
        return 1
    python = args.python.resolve()
    candidate = args.candidate.resolve()
    impls = {
        "original": {"argv": [str(python), "-I", str(source)], "cwd": str(source.parent),
                     "files": [str(python), str(source)]
                     + [str(p) for d in python.parent.parent.glob("lib/python3.*") for p in d.rglob("*")
                        if p.is_file()]
                     + [str(p) for p in python.parent.parent.glob("lib/libpython3*.so*")]},
        "candidate": {"argv": [str(candidate)], "cwd": str(source.parent), "files": [str(candidate)]},
    }
    lib = next(iter(sorted(python.parent.parent.glob("lib/libpython3*.so*"))), None)
    footprint = {
        "original": python.stat().st_size + source.stat().st_size + (lib.stat().st_size if lib else 0),
        "candidate": candidate.stat().st_size,
    }
    expected = verification["stdout_sha256"]

    for impl in impls.values():  # warm-up, not recorded
        run_once(impl["argv"], impl["cwd"], expected)

    runs = []
    pair_index = 0
    for mode, count in (("warm", args.warm), ("cold", args.cold)):
        for _ in range(count):
            order = ["original", "candidate"] if pair_index % 2 == 0 else ["candidate", "original"]
            for position, name in enumerate(order):
                if mode == "cold":
                    evict(impls[name]["files"])
                result = run_once(impls[name]["argv"], impls[name]["cwd"], expected)
                result.update({"run_id": uuid.uuid4().hex, "pair": pair_index, "mode": mode,
                               "implementation": name, "order_position": position})
                runs.append(result)
            pair_index += 1

    context = host_context()
    workload = {"original_args": ["-I", "source.py"], "candidate_args": [], "stdin": "", "cwd": "job project dir"}
    raw = {
        "kind": "soulforge_resource_samples",
        "version": "draft-1",
        "qualification": "Raw sampler output for review; not approval, not a release or performance claim.",
        "created_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
        "sampler_version": SAMPLER_VERSION,
        "job": {"id": job["id"], "revision": job["revision"], "source_sha256": job["source"]["sha256"],
                "rust_sha256": rust["sha256"] if rust else None, "stdout_sha256": expected},
        "host": context,
        "toolchain_id": args.toolchain_id,
        "implementations": {
            name: {"argv": [Path(a).name if os.sep in a else a for a in impl["argv"]],
                   "executable_sha256": sha256_file(impl["argv"][0]),
                   "footprint_bytes": footprint[name]}
            for name, impl in impls.items()
        },
        "method": {
            "tree": "root pid plus /proc/<pid>/task/*/children descendants, polled without sleep",
            "working_set_bytes": "sum of smaps_rollup Rss over live tree",
            "private_bytes": "sum of smaps_rollup Private_Clean+Private_Dirty+Private_Hugetlb",
            "cpu": "utime+stime of live tree plus root cutime+cstime, clock ticks",
            "time_zero": "Popen return (after successful exec); fork+exec cost recorded separately as spawn_us",
            "startup": "time zero to first stdout byte; v1 conversion floors to ms with minimum 1",
            "cold": "posix_fadvise DONTNEED on the program's own files before each run; not a reboot or drop_caches",
            "warm": "one unrecorded run of each implementation before warm trials",
            "order": "alternating original/candidate first per pair",
            "footprint_original": "interpreter executable + libpython (if present) + source bytes; stdlib excluded",
            "footprint_candidate": "candidate executable bytes",
        },
        "workload": workload,
        "runs": runs,
    }
    args.raw_out.write_text(json.dumps(raw, indent=1) + "\n")

    failures = [r for r in runs if not r["stdout_match"] or r["exit_code"] != 0]
    problems = []
    core_pairs = []
    by_pair = {}
    for r in runs:
        by_pair.setdefault(r["pair"], {})[r["implementation"]] = r
    for index in sorted(by_pair):
        entry = {"mode": by_pair[index]["original"]["mode"]}
        for name in ("original", "candidate"):
            r = by_pair[index][name]
            core, reason = to_core_run(r)
            if reason:
                problems.append(f"{r['run_id']} ({r['mode']} {name}): {reason}")
                continue
            entry[name] = {"run_id": r["run_id"], "startup_ms": core["startup_ms"],
                           "footprint_bytes": footprint[name], "samples": core["samples"]}
        core_pairs.append(entry)

    print(f"raw evidence: {args.raw_out} sha256 {sha256_file(args.raw_out)} ({len(runs)} runs)")
    if failures:
        print(f"BEHAVIOR MISMATCH in {len(failures)} run(s); core evidence not written", file=sys.stderr)
        return 1
    if args.core_out:
        if problems:
            print(f"core v1 evidence NOT written: {len(problems)} of {len(runs)} runs not representable", file=sys.stderr)
            for p in problems:
                print("  " + p, file=sys.stderr)
            return 3
        evidence = {
            "version": "1", "job_id": job["id"], "revision": job["revision"],
            "source_sha256": job["source"]["sha256"], "rust_sha256": rust["sha256"],
            "stdout_sha256": expected, "whole_process_tree": True,
            "workload_sha256": sha256_json(workload), "environment_sha256": sha256_json(context),
            "toolchain_id": args.toolchain_id, "hardware": context["cpu"][:128], "os": context["os"][:128],
            "power_mode": f"profile={context['platform_profile']} governor={context['cpu0_governor']}"[:128],
            "workload": "verified greeting, no args, empty stdin", "sampler_version": SAMPLER_VERSION,
            "pairs": core_pairs,
        }
        args.core_out.write_text(json.dumps(evidence, indent=1) + "\n")
        print(f"core evidence: {args.core_out} sha256 {sha256_file(args.core_out)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
