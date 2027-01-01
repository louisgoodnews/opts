"""Change-based selection for the local CI (OPTS-232): which check modules and which cargo packages a diff touches.

`plan` is pure: it takes the changed paths, the workspace graph and the changed files that name an
operating system in `cfg`, and returns a `Plan`. `load_graph` reads the manifests (no cargo run).
A path no rule knows widens the run to the whole workspace: a missed crate would be a false pass,
a wide run is only slower. The rules are in docs/dev/research/gate-select-handback.md and tested in
scripts/test_local_ci.py.
"""
from __future__ import annotations

import re
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

# Security controls that run on every gate, whatever the change (OPTS-232).
ALWAYS = ("10-hygiene", "45-deny", "80-advisories", "88-secrets")
# A crate with this many transitive dependents is shared: a change to it widens the run to the workspace.
# 40, decision 0090 (measured on the workspace graph: 30 widened 55 of 133 crates, 40 widens 19).
SHARED_DEPENDENTS = 40
# Manifests, lockfile and build scripts: a change to them widens the run to the whole workspace.
WIDE_NAMES = {"Cargo.toml", "Cargo.lock", "build.rs", "rust-toolchain.toml"}
# Paths that belong to no crate (the root package is `src/`, its own entry in the graph).
NO_CRATE_DIRS = ("docs/", "scripts/", "assets/", ".github/", "fuzz/")
# The planning files and the script that generates their views: `planning.py check` runs in 20-docs.
PLANNING_DIRS = ("docs/planning/", "scripts/planning/")
# The cargo modules: they compile the packages of the plan (`-p`), or the workspace when widened.
CARGO_MODULES = ("15-format", "25-structure", "50-clippy", "55-check", "60-test", "70-rustdoc", "86-unused-deps")
# A `cfg` predicate that names an operating system, also inside any/all/not (decision 0092).
CFG_OS = re.compile(r"\bcfg(?:_attr)?!?\([^\n]*\b(?:windows|unix|target_os|target_family)\b")
WIDE = "*"
DEPENDENCY_TABLES = ("dependencies", "dev-dependencies", "build-dependencies")


@dataclass
class Graph:
    """`dirs` maps a crate directory (`crates/x`, or `src` for the root package) to its package name;
    `deps` maps a package to the workspace packages it depends on."""
    dirs: dict[str, str]
    deps: dict[str, set[str]]


@dataclass
class Plan:
    """The modules to run and the cargo packages (`None`: the whole workspace)."""
    modules: set[str] = field(default_factory=set)
    packages: list[str] | None = field(default_factory=list)
    os_all: bool = False
    reasons: list[str] = field(default_factory=list)


def _dep_names(manifest: dict) -> set[str]:
    """Package names of the dependencies in every table of a manifest, renamed ones included."""
    tables = [manifest] + list(manifest.get("target", {}).values())
    names = set()
    for table in tables:
        for section in DEPENDENCY_TABLES:
            for key, spec in table.get(section, {}).items():
                names.add(spec.get("package", key) if isinstance(spec, dict) else key)
    return names


def load_graph(root: Path) -> Graph:
    """Reads the root manifest and the member manifests of the workspace."""
    top = tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))
    dirs = {"src": top["package"]["name"]}
    manifests = {dirs["src"]: top}
    for pattern in top["workspace"]["members"]:
        for path in sorted(root.glob(pattern)):
            data = tomllib.loads((path / "Cargo.toml").read_text(encoding="utf-8"))
            dirs[path.relative_to(root).as_posix()] = data["package"]["name"]
            manifests[data["package"]["name"]] = data
    names = set(dirs.values())
    deps = {name: _dep_names(data) & names for name, data in manifests.items()}
    return Graph(dirs=dirs, deps=deps)


def owner(path: str, dirs: dict[str, str]) -> str:
    """The package that owns a changed path, WIDE for an unknown or workspace-wide path, '' for none."""
    name = path.rsplit("/", 1)[-1]
    if name in WIDE_NAMES or path.startswith(".cargo/"):
        return WIDE
    for directory, package in dirs.items():
        if path.startswith(directory + "/"):
            return package
    if "/" not in path or path.startswith(NO_CRATE_DIRS):
        return ""
    return WIDE


def dependents(graph: Graph, package: str) -> set[str]:
    """Every package that depends on `package`, directly or through others (cycles are cut)."""
    found: set[str] = set()
    todo = [package]
    while todo:
        current = todo.pop()
        for name, deps in graph.deps.items():
            if current in deps and name not in found and name != package:
                found.add(name)
                todo.append(name)
    return found


def plan(files: list[str], graph: Graph, cfg_files: set[str]) -> Plan:
    """The modules, packages and systems that a change to `files` needs. Pure: no git, no cargo."""
    out = Plan(modules=set(ALWAYS))
    owners = {f: owner(f, graph.dirs) for f in files}
    wide = sorted(f for f, o in owners.items() if o == WIDE)
    crates = {o for o in owners.values() if o not in ("", WIDE)}
    manifest = any(f.rsplit("/", 1)[-1] in ("Cargo.toml", "Cargo.lock") for f in files)
    for f in files:
        if f.endswith(".md") or f.startswith(("docs/", *PLANNING_DIRS)):
            out.modules.add("20-docs")
        if f.startswith("docs/"):
            out.modules.add("75-mdbook")
        if f.startswith("scripts/"):
            out.modules.add("30-script-tests")
        if f.endswith((".sh", ".ps1")):
            out.modules.add("35-shell")
        if f.startswith("assets/"):
            out.modules.add("28-assets")
        if f.startswith(".github/"):
            out.modules.add("82-workflows")
        if f.endswith("-known.txt"):
            out.modules.add("25-structure")
        if f in cfg_files:
            out.os_all = True
            out.reasons.append(f"{f} names an operating system in cfg")
    cargo = bool(crates) or bool(wide)
    if manifest:
        out.modules |= {"40-lockfile", "20-docs"}
        out.os_all = True
        out.reasons.append("a manifest or lockfile changed: the workspace and the other systems")
    for f in wide:
        out.reasons.append(f"{f}: outside every crate, the whole workspace runs")
    if cargo:
        out.modules |= set(CARGO_MODULES)
        if wide or manifest:
            out.packages = None
        else:
            selected = _closure(crates, graph, out)
            out.packages = None if out.packages is None else sorted(selected)
    if out.packages is None or "opts-hardware" in out.packages:
        out.modules.add("90-hardware-targets")
    if out.os_all:
        out.modules.add("65-other-os")
    return out


def _closure(crates: set[str], graph: Graph, out: Plan) -> set[str]:
    """The changed crates and their dependents; a shared crate (many dependents) widens to the workspace."""
    selected = set(crates)
    for crate in sorted(crates):
        found = dependents(graph, crate)
        if len(found) >= SHARED_DEPENDENTS:
            out.packages = None
            out.reasons.append(f"{crate} is shared ({len(found)} dependents): the whole workspace runs")
        selected |= found
    return selected
