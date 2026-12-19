"""Local artifact handling and optional, fail-closed Docker checks."""
import json
import subprocess
import uuid
import zipfile
from hashlib import sha256
from pathlib import Path
from tempfile import TemporaryDirectory
from time import monotonic

from translate import Translator

CARGO = b"""[package]
name = "reconstruction"
version = "0.1.0"
edition = "2024"
publish = false

[workspace]
"""
PYTHON = "python:3.13-slim"
RUST = "rust:1.90-slim"


def isolated(image, command, data):
    name = "soulforge-" + uuid.uuid4().hex
    args = ["docker", "run", "--name", name, "--rm", "--pull=never", "-i",
            "--network=none", "--read-only", "--cap-drop=ALL",
            "--security-opt=no-new-privileges", "--user=65534:65534",
            "--pids-limit=64", "--memory=768m", "--cpus=1",
            "--tmpfs=/tmp:rw,exec,nosuid,nodev,size=128m", "-w", "/tmp",
            image, *command]
    start = monotonic()
    try:
        result = subprocess.run(args, input=data, capture_output=True, timeout=45)
    except FileNotFoundError as exc:
        raise ValueError("Docker is required for verification. Draft files remain available.") from exc
    except (subprocess.TimeoutExpired, KeyboardInterrupt) as exc:
        subprocess.run(["docker", "rm", "-f", name], capture_output=True, timeout=10)
        raise ValueError("verification interrupted or timed out") from exc
    if result.returncode or result.stderr:
        detail = result.stderr[:2048].decode("utf-8", "replace")
        raise ValueError(f"{image} exited {result.returncode}: {detail}")
    return result.stdout, round((monotonic() - start) * 1000, 2)


def verify(source, rust, expected):
    original, baseline = isolated(PYTHON, ["python", "-I", "-X", "utf8", "-"], source)
    if original != expected:
        raise ValueError("Python output differs from the reviewed contract")
    candidate, elapsed = isolated(RUST, ["sh", "-ec",
        "rustc --edition=2024 -A unused -O -o /tmp/app - && exec /tmp/app"], rust)
    if candidate != original:
        raise ValueError("Rust output differs from Python")
    return {"status": "passed", "images": [PYTHON, RUST],
            "stdout_sha256": sha256(original).hexdigest(),
            "python_container_ms": baseline, "rust_build_and_run_container_ms": elapsed}


def encoded(value):
    return json.dumps(value, indent=2, sort_keys=True).encode("ascii") + b"\n"


def pipeline(args, output, source, analysis, read_file, directory):
    directory(output)
    if json.loads(read_file(output / "analysis.json", 16000000)) != analysis:
        raise ValueError("source or inventory changed since analysis")
    rust, contract = Translator().translate(source)
    draft = output / "draft"
    files = {"src/main.rs": rust, "Cargo.toml": CARGO, "contract.json": encoded(contract)}
    if args.action == "draft":
        with TemporaryDirectory(dir=output) as folder:
            stage = Path(folder) / "draft"
            stage.mkdir()
            (stage / "src").mkdir()
            for name, data in files.items():
                (stage / name).write_bytes(data)
            if draft.exists():
                raise ValueError("draft already exists")
            stage.rename(draft)
        print(draft)
        return
    directory(draft)
    directory(draft / "src")
    if any(read_file(draft / name) != data for name, data in files.items()):
        raise ValueError("draft differs from translation. Use a fresh job.")
    if not args.approve:
        raise ValueError("review contract.json and src/main.rs before passing --approve")
    report = verify(source, rust, contract["stdout"].encode())
    report.update({key: contract[key] for key in ("source_sha256", "rust_sha256")})
    if args.action == "verify":
        print(encoded(report).decode())
        return
    files.update({"verification.json": encoded(report), "analysis.json": encoded(analysis)})
    files["checksums.json"] = encoded({name: sha256(data).hexdigest() for name, data in files.items()})
    destination = output / "verified.zip"
    with TemporaryDirectory(dir=output) as folder:
        temp = Path(folder) / "bundle.zip"
        with zipfile.ZipFile(temp, "x", zipfile.ZIP_DEFLATED) as archive:
            for name, data in files.items():
                archive.writestr(name, data)
        destination.hardlink_to(temp)
    print(destination)
