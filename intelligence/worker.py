"""Local, static Python source inventory. Never import the supplied program."""
import argparse
import ast
import json
import re
import sys
import warnings
from hashlib import sha256
from pathlib import Path

SCHEMA = json.loads((Path(__file__).resolve().parents[1] / "schemas/job.schema.json").read_text())
LIMIT = 1024 * 1024


def unique(pairs):
    if len(dict(pairs)) != len(pairs):
        raise ValueError("duplicate job field")
    return dict(pairs)


def validate(job):
    fields = SCHEMA["properties"]
    if not isinstance(job, dict) or job.keys() != fields.keys():
        raise ValueError("expected fields " + ", ".join(fields))
    for key, rule in fields.items():
        if "const" in rule and job[key] != rule["const"]:
            raise ValueError(f"invalid {key}")
    if not isinstance(job["id"], str) or not re.fullmatch(fields["id"]["pattern"], job["id"]):
        raise ValueError("invalid id")
    return job


def read_file(path, limit=LIMIT):
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"expected regular file at {path}")
    with path.open("rb") as stream:
        data = stream.read(limit + 1)
    if len(data) > limit:
        raise ValueError(f"file exceeds {limit} bytes")
    return data


def load(path):
    return validate(json.loads(read_file(path, 4096).decode("utf-8"), object_pairs_hook=unique))


def inventory(data):
    with warnings.catch_warnings():
        warnings.simplefilter("ignore", SyntaxWarning)
        tree = ast.parse(data.decode("utf-8-sig"))
    kinds = (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.Import, ast.ImportFrom)
    return {"sha256": sha256(data).hexdigest(),
            "symbols": [{"kind": type(n).__name__, "line": n.lineno,
                         "name": getattr(n, "name", None) or ast.unparse(n)}
                        for n in ast.walk(tree) if isinstance(n, kinds)]}


def directory(path):
    if path.is_symlink() or path.is_junction() or not path.is_dir():
        raise ValueError(f"expected local directory at {path}")
    return path


def run(args):
    if args.action == "validate":
        print("Valid job", load(args.manifest)["id"])
        return
    root = directory(args.workspace)
    projects = directory(root / "projects")
    artifacts = directory(root / "artifacts")
    job = validate({"id": args.id, **{k: v["const"] for k, v in SCHEMA["properties"].items()
                                      if "const" in v}})
    project = projects / ("job-" + args.id)
    if args.action == "import":
        data = read_file(args.source)
        data.decode("utf-8-sig")
        project.mkdir()
        with (project / job["input"]).open("xb") as stream:
            stream.write(data)
        with (project / "job.json").open("x") as stream:
            json.dump(job, stream)
        print(project / "job.json")
        return
    saved = load(directory(project) / "job.json")
    if saved != job:
        raise ValueError("job does not match project")
    source = read_file(project / job["input"])
    report = {"job": job, **inventory(source)}
    output = artifacts / ("job-" + args.id)
    if args.action == "inventory":
        if not output.exists() or not (output / job["output"]).is_file():
            raise ValueError("run analyze first")
        directory(output)
        read_file(output / job["output"], 16000000)
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        from inventory import build_inventory, dumps_inventory
        text = dumps_inventory(build_inventory(source, job["id"]))
        with (output / "inventory.json").open("x", encoding="utf-8", newline="\n") as stream:
            stream.write(text)
        print(output / "inventory.json")
        return
    if args.action != "analyze":
        sys.path.insert(0, str(Path(__file__).resolve().parent))
        from pipeline import pipeline
        pipeline(args, output, source, report, read_file, directory)
        return
    output.mkdir()
    with (output / job["output"]).open("x") as stream:
        json.dump(report, stream, indent=2)
    print(output / job["output"])


def main():
    parser = argparse.ArgumentParser()
    commands = parser.add_subparsers(dest="action", required=True)
    commands.add_parser("validate").add_argument("manifest", type=Path)
    for action in ("import", "analyze", "inventory", "draft", "verify", "export"):
        cmd = commands.add_parser(action)
        cmd.add_argument("id")
        if action == "import":
            cmd.add_argument("source", type=Path)
        if action in ("verify", "export"):
            cmd.add_argument("--approve", action="store_true")
        cmd.add_argument("--workspace", type=Path, default=Path("workspace"))
    try:
        run(parser.parse_args())
    except (ValueError, OSError, SyntaxError, RecursionError) as error:
        sys.exit(str(error))


if __name__ == "__main__":
    main()
