#!/usr/bin/env python3
"""App security policy check (CI job `audit`). Requires Python >= 3.11 (tomllib).

Fails if:
  1. any direct dependency in Cargo.toml (root, core, src-tauri) or package.json
     is not listed in scripts/allowed-dependencies.txt, or a Cargo dependency is
     redirected (git/registry source, [patch]/[replace]), or an npm spec is not
     a plain registry version;
  2. a capability (src-tauri/capabilities/**, or inline in tauri.conf.json)
     grants shell:/http:/fs:/updater: permissions or IPC for remote URLs;
  3. the CSP in src-tauri/tauri.conf.json differs from EXPECTED_CSP;
  4. a Tauri config overlay or custom permission directory exists, which could
     change the CSP/capabilities without touching the files checked above.

Usage: python3 scripts/check-app-policy.py [repo-root]
"""
import json
import re
import sys
import tomllib
from pathlib import Path

EXPECTED_CSP = "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:"
CARGO_MANIFESTS = ["Cargo.toml", "core/Cargo.toml", "src-tauri/Cargo.toml"]
DEP_TABLES = ["dependencies", "dev-dependencies", "build-dependencies"]
NPM_SECTIONS = ["dependencies", "devDependencies", "optionalDependencies", "peerDependencies"]
FORBIDDEN_PERMISSION = re.compile(r"""["'](shell|http|fs|updater):[^/]""")
REMOTE_KEY = re.compile(r"""["']?remote["']?\s*[:=]""")

HOW_TO_ADD = """
How to add a dependency legitimately:
  1. Add a line "<cargo|npm> <name>" to scripts/allowed-dependencies.txt
     in the same pull request that adds the dependency.
  2. Explain in the PR why it is needed. The code owner reviews it
     (.github/CODEOWNERS covers scripts/ and every manifest).
A crate or package that can reach the network (HTTP, sockets, upload,
updater, opener/shell) is a SECURITY-RELEVANT change: this app promises
users that their contacts never leave their computer."""

root = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
errors: list[str] = []
dep_errors = False


def load_allowlist() -> set[tuple[str, str]]:
    allowed = set()
    path = root / "scripts/allowed-dependencies.txt"
    for line in path.read_text(encoding="utf-8").splitlines():
        line = line.split("#", 1)[0].strip()
        if line:
            eco, name = line.split()
            allowed.add((eco, name))
    return allowed


def cargo_dep_tables(doc: dict, where: str):
    """Yield (location, table) for every dependency table in a Cargo manifest."""
    for t in DEP_TABLES:
        if t in doc:
            yield f"[{t}]", doc[t]
    for target, tdoc in doc.get("target", {}).items():
        for t in DEP_TABLES:
            if t in tdoc:
                yield f"[target.{target}.{t}]", tdoc[t]
    ws = doc.get("workspace", {})
    if "dependencies" in ws:
        yield "[workspace.dependencies]", ws["dependencies"]


def check_cargo(allowed):
    global dep_errors
    for rel in CARGO_MANIFESTS:
        path = root / rel
        if not path.exists():
            continue
        doc = tomllib.loads(path.read_text(encoding="utf-8"))
        for key in ("patch", "replace"):
            if key in doc:
                errors.append(f"{rel}: [{key}] is not allowed (it can swap a crate's source)")
                dep_errors = True
        for loc, table in cargo_dep_tables(doc, rel):
            for name, spec in table.items():
                real = spec.get("package", name) if isinstance(spec, dict) else name
                if ("cargo", real) not in allowed or ("cargo", name) not in allowed:
                    errors.append(f"{rel} {loc}: dependency '{real}' is not in scripts/allowed-dependencies.txt")
                    dep_errors = True
                if isinstance(spec, dict):
                    for src in ("git", "registry", "registry-index"):
                        if src in spec:
                            errors.append(f"{rel} {loc}: '{name}' uses a '{src}' source; only crates.io or local paths are allowed")
                            dep_errors = True


def check_npm(allowed):
    global dep_errors
    path = root / "package.json"
    doc = json.loads(path.read_text(encoding="utf-8"))
    for section in NPM_SECTIONS:
        for name, spec in doc.get(section, {}).items():
            if ("npm", name) not in allowed:
                errors.append(f"package.json {section}: '{name}' is not in scripts/allowed-dependencies.txt")
                dep_errors = True
            if not re.fullmatch(r"[\w.^~<>=| -]+", str(spec)):
                errors.append(f"package.json {section}: '{name}' spec '{spec}' is not a plain registry version")
                dep_errors = True
    for key in ("overrides", "resolutions"):
        if key in doc:
            errors.append(f"package.json: '{key}' is not allowed without updating this check")
            dep_errors = True


def check_capabilities():
    capdir = root / "src-tauri/capabilities"
    files = sorted(p for p in capdir.rglob("*") if p.is_file()) if capdir.is_dir() else []
    if not files:
        errors.append("no capability files found under src-tauri/capabilities")
    conf = root / "src-tauri/tauri.conf.json"
    if conf.exists():
        files.append(conf)
    for f in files:
        text = f.read_text(encoding="utf-8")
        for n, line in enumerate(text.splitlines(), 1):
            if FORBIDDEN_PERMISSION.search(line):
                errors.append(f"{f.relative_to(root)}:{n}: forbidden permission: {line.strip()}")
            if REMOTE_KEY.search(line):
                errors.append(f"{f.relative_to(root)}:{n}: capability grants IPC to remote URLs: {line.strip()}")


def check_csp():
    conf = root / "src-tauri/tauri.conf.json"
    doc = json.loads(conf.read_text(encoding="utf-8"))
    security = doc.get("app", {}).get("security", {})
    csp = security.get("csp")
    if csp != EXPECTED_CSP:
        errors.append(f"src-tauri/tauri.conf.json: CSP changed.\n    expected: {EXPECTED_CSP!r}\n    found:    {csp!r}\n"
                      "    (to change it on purpose, update EXPECTED_CSP in scripts/check-app-policy.py in the same reviewed PR)")
    for key in ("devCsp", "dangerousDisableAssetCspModification", "capabilities"):
        if key in security:
            errors.append(f"src-tauri/tauri.conf.json: app.security.{key} is not allowed")


def check_overlays():
    tdir = root / "src-tauri"
    patterns = ["tauri.*.conf.json", "tauri.conf.json5", "tauri.*.conf.json5", "Tauri.toml", "Tauri.*.toml"]
    for pat in patterns:
        for p in sorted(tdir.glob(pat)):
            errors.append(f"{p.relative_to(root)}: Tauri config overlays are not allowed (they could override CSP/capabilities)")
    if (tdir / "permissions").exists():
        errors.append("src-tauri/permissions/ exists: custom app permissions are not allowed without updating this check")


allowed = load_allowlist()
check_cargo(allowed)
check_npm(allowed)
check_capabilities()
check_csp()
check_overlays()

if errors:
    for e in errors:
        print(f"::error::{e}")
    if dep_errors:
        print(HOW_TO_ADD)
    print("\nApp policy check FAILED (see docs/release-checklist.md, Part D).")
    sys.exit(1)
print("App policy check passed.")
