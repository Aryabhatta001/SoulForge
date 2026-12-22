"""Read-only hardware compatibility interface validator (roadmap 0.8.1)."""
import json

FORBIDDEN_CAPABILITIES = frozenset({"firmware_write", "driver_modify", "oem_replace"})


def validate_hardware_interface(spec: dict) -> dict:
    """Validate that a documented hardware integration stays strictly read-only."""
    if not isinstance(spec, dict):
        raise ValueError("hardware spec must be a dict")
    device = spec.get("device")
    supported = spec.get("supported_read_only", [])
    unsupported = spec.get("unsupported", [])
    requested = set(spec.get("requested_capabilities", []))

    if not isinstance(device, str) or not device.strip():
        raise ValueError("device name is required")
    violations = sorted(requested & FORBIDDEN_CAPABILITIES)
    if violations:
        raise ValueError(f"forbidden hardware capability requested: {', '.join(violations)}")

    return {
        "version": "1",
        "device": device.strip(),
        "read_only": True,
        "supported_read_only": sorted(set(supported)),
        "unsupported": sorted(set(unsupported)),
        "oem_replacement_promise": False,
    }


def dumps_hardware_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
