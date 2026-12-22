"""Dependency capability, alternative, and footprint mapper (roadmap 0.2.2)."""
import json

KNOWN_MAPPINGS = {
    "requests": {
        "capabilities": ["http_client"],
        "rust_alternative": "ureq",
        "gaps": ["session cookie jars", "requests-specific hook plugins"],
        "equivalent": False,
    },
    "json": {
        "capabilities": ["json_parse", "json_serialize"],
        "rust_alternative": "serde_json",
        "gaps": ["non-standard NaN/Infinity defaults"],
        "equivalent": False,
    },
    "argparse": {
        "capabilities": ["cli_flags", "help_text"],
        "rust_alternative": "clap",
        "gaps": ["custom Python type callables", "dynamic subparsers"],
        "equivalent": False,
    },
}


def evaluate_dependencies(
    dependencies: list[str],
    *,
    prohibited: frozenset[str] = frozenset(),
    approved_substitutions: dict[str, str] | None = None,
) -> dict:
    """Map dependencies without inventing equivalence or allowing prohibited packages."""
    approved = approved_substitutions or {}
    items = []
    blocked = []
    unmapped = []

    for dep in sorted(set(dependencies)):
        if dep in prohibited:
            entry = {
                "dependency": dep,
                "status": "prohibited",
                "alternative": None,
                "capabilities": [],
                "gaps": ["explicitly prohibited dependency"],
                "equivalent": False,
            }
            blocked.append(dep)
        elif dep in KNOWN_MAPPINGS:
            info = KNOWN_MAPPINGS[dep]
            chosen = approved.get(dep)
            status = "approved_substitution" if chosen == info["rust_alternative"] else "review_required"
            entry = {
                "dependency": dep,
                "status": status,
                "alternative": info["rust_alternative"],
                "capabilities": list(info["capabilities"]),
                "gaps": list(info["gaps"]),
                "equivalent": info["equivalent"],
            }
        else:
            entry = {
                "dependency": dep,
                "status": "unmapped",
                "alternative": None,
                "capabilities": [],
                "gaps": ["no verified mapping; equivalence not invented"],
                "equivalent": False,
            }
            unmapped.append(dep)
        items.append(entry)

    return {
        "version": "1",
        "dependencies": items,
        "prohibited_found": blocked,
        "unmapped_found": unmapped,
        "ready": not blocked and not unmapped,
    }


def dumps_dependency_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
