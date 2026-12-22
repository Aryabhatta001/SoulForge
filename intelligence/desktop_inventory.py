"""Static Electron / desktop app analyzer (roadmap 0.4). Never executes desktop code."""
import json
import re
from hashlib import sha256

LIMIT = 1024 * 1024
SCHEMA_VERSION = "1"

_IPC_MAIN_RE = re.compile(r"""\bipcMain\.(handle|on)\(\s*['"]([^'"]+)['"]""")
_IPC_RENDERER_RE = re.compile(r"""\bipcRenderer\.(invoke|send)\(\s*['"]([^'"]+)['"]""")
_ROUTE_RE = re.compile(r"""\.(loadFile|loadURL)\(\s*['"]([^'"]+)['"]""")
_MENU_RE = re.compile(r"\bMenu\.buildFromTemplate\s*\(")
_WINDOW_RE = re.compile(r"\bnew\s+BrowserWindow\s*\(")
_NODE_INTEGRATION_RE = re.compile(r"\bnodeIntegration\s*:\s*true\b")
_CONTEXT_ISOLATION_RE = re.compile(r"\bcontextIsolation\s*:\s*false\b")


def analyze_electron_source(data: bytes, *, module_id: str) -> dict:
    """Extract Electron routes, menus, IPC actions, windows, and security unknowns statically."""
    if not isinstance(data, (bytes, bytearray)):
        raise ValueError("source data must be bytes")
    data = bytes(data)
    if len(data) > LIMIT:
        raise ValueError(f"file exceeds {LIMIT} bytes")

    text = data.decode("utf-8-sig")
    windows = []
    routes = []
    menus = []
    ipc_channels = []
    unknowns = []

    for lineno, line in enumerate(text.splitlines(), start=1):
        if line.strip().startswith("//"):
            continue
        if _WINDOW_RE.search(line):
            windows.append({"kind": "BrowserWindow", "line": lineno})
        if _MENU_RE.search(line):
            menus.append({"kind": "Menu.buildFromTemplate", "line": lineno})
        for m in _ROUTE_RE.finditer(line):
            routes.append({"api": m.group(1), "target": m.group(2), "line": lineno})
        for m in _IPC_MAIN_RE.finditer(line):
            ipc_channels.append({"side": "main", "api": m.group(1), "channel": m.group(2), "line": lineno})
        for m in _IPC_RENDERER_RE.finditer(line):
            ipc_channels.append({"side": "renderer", "api": m.group(1), "channel": m.group(2), "line": lineno})
        if _NODE_INTEGRATION_RE.search(line):
            unknowns.append({"line": lineno, "reason": "nodeIntegration: true exposes Node APIs to renderer"})
        if _CONTEXT_ISOLATION_RE.search(line):
            unknowns.append({"line": lineno, "reason": "contextIsolation: false disables preload boundary"})

    return {
        "version": SCHEMA_VERSION,
        "module_id": module_id,
        "sha256": sha256(data).hexdigest(),
        "windows": windows,
        "routes": routes,
        "menus": menus,
        "ipc_channels": ipc_channels,
        "unknowns": unknowns,
    }


def dumps_electron_report(report: dict) -> str:
    return json.dumps(report, indent=2, ensure_ascii=False) + "\n"
