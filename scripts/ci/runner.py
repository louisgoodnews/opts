"""Runs the check modules of one local CI run (ISS-231).

The modules that do not build run in a second strand beside the build chain. The build chain takes
the build lock once for its whole run (a caller that already holds it sets OPTS_BUILD_LOCK_HELD, and
the runner does not wait for it). Every module keeps its own log; `local_ci.py` writes the summary from
`Context.done` after both strands end. `serial=True` runs the modules one after another, the old order,
for measuring the gain. A module whose result is reused (ISS-234) is not run: `Context.reuse` names it.
"""
from __future__ import annotations

import contextlib
import os
import re
import subprocess
import sys
import threading
import time
from pathlib import Path
from typing import Callable

import cilib
from prflow.lock import build_lock
from skipcount import inner_skips

ROOT = Path(__file__).resolve().parent.parent.parent
_console_open = True
_console_guard = threading.Lock()


class Module:
    """One file of the checks folder, with the fields of its header."""

    def __init__(self, path: Path):
        self.path, self.name, self.short = path, path.stem, path.stem.split("-", 1)[-1]
        fields = dict(re.findall(r"^# (desc|group|mirrors|builds): (.+)$", path.read_text(encoding="utf-8"), re.M))
        self.desc, self.group, self.mirrors = (fields.get(k, "") for k in ("desc", "group", "mirrors"))
        # Modules that compile take the build lock; `# builds: yes` marks one outside the build groups.
        self.builds = self.group in ("build", "os") or fields.get("builds") == "yes"

    def named_in(self, names: list[str]) -> bool:
        return self.name in names or self.short in names


def shown(path: Path) -> str:
    """The path as printed: relative to the repository where it lies inside."""
    return path.relative_to(ROOT).as_posix() if path.is_relative_to(ROOT) else str(path)


def build_lock_file() -> Path:
    """The lock that runs builds one at a time: OPTS_BUILD_LOCK, else prflow's file in the git common dir."""
    if os.environ.get("OPTS_BUILD_LOCK"):
        return Path(os.environ["OPTS_BUILD_LOCK"])
    common = cilib.output(["git", "rev-parse", "--path-format=absolute", "--git-common-dir"])
    return Path(common or ROOT / ".git") / "prflow" / "build.lock"


class Context:
    """What one run shares between its strands: the environment, the log folder, the lock and the results."""

    def __init__(self, env: dict[str, str], folder: Path, *, serial: bool, fail_fast: bool, held: bool,
                 reuse: Callable[[Module], str] | None = None):
        self.env, self.folder, self.lock_file = env, folder, build_lock_file()
        self.serial, self.fail_fast, self.held, self.reuse = serial, fail_fast, held, reuse
        self.stop, self.guard = threading.Event(), threading.Lock()
        self.done: dict[str, tuple[str, str]] = {}  # module name -> (result, summary row)
        self.index: dict[str, str] = {}              # module name -> "3/12" for the header line
        self.inner: dict[str, list[tuple[str, int]]] = {}  # module -> (file, skipped tests) (ISS-244)

    @property
    def parallel(self) -> bool:
        return not self.serial


def echo(line: str, prefix: str = "") -> None:
    """Prints a line to the console, whole: `print` writes the text and the line end separately, and the other
    strand could write in between (ISS-254). A closed or failing console only stops the echo: the logs keep
    every line and the run goes on (ISS-229)."""
    global _console_open
    if not _console_open:
        return
    try:
        with _console_guard:
            print(f"{prefix}{line}", flush=True)
    except (OSError, ValueError):
        _console_open = False


def run_process(module: Module, log_path: Path, ctx: Context) -> int:
    """Runs one module; its output goes to the console (prefixed while two strands run) and to its log."""
    prefix = f"{module.name} | " if ctx.parallel else ""
    env = {**ctx.env, "PYTHONUTF8": "1"}
    with log_path.open("wb") as log, subprocess.Popen(
            [sys.executable, str(module.path)], cwd=ROOT, env=env, stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT) as process:
        for line in process.stdout:
            log.write(line)
            echo(line.decode("utf-8", "replace").rstrip("\r\n"), prefix)
    return process.returncode


def read_log(path: Path) -> str:
    """The text of a module's log; empty when it cannot be read (the module then has no skips to name)."""
    try:
        return path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return ""


def run_one(module: Module, ctx: Context) -> None:
    """Runs (or reuses) one module and records its result. An error that stops the module is a failure."""
    echo(f"\n=== [{ctx.index[module.name]}] {module.name}: {module.desc} ===")
    start, log_path = time.monotonic(), ctx.folder / f"{module.name}.log"
    reused = ctx.reuse(module) if ctx.reuse else ""
    try:
        if reused:
            log_path.write_text(f"not run: its result is reused from hook evidence (ISS-234)\n{reused}\n",
                                encoding="utf-8")
            echo(f"reused: {reused}")
            code = 0
        else:
            code = run_process(module, log_path, ctx)
    except OSError as error:  # the log cannot be written: this module fails, the run goes on
        echo(f"cannot run {module.name}: {error}")
        code = 1
    result = "pass" if reused else {0: "pass", cilib.SKIP: "SKIP"}.get(code, "FAIL")
    row = f"{result:<6} {module.name:<20} {time.monotonic() - start:5.0f} s  {shown(log_path)}"
    skips = [] if reused else inner_skips(read_log(log_path), module.name)
    with ctx.guard:
        ctx.done[module.name] = (result, row)
        if skips:
            ctx.inner[module.name] = skips
    if result == "FAIL" and ctx.fail_fast:
        ctx.stop.set()


def run_strand(modules: list[Module], ctx: Context, whole_lock: bool) -> None:
    """Runs one strand in order. With `whole_lock` the strand holds the build lock for its whole run;
    otherwise each building module takes it for its own run (serial mode)."""
    needs = not ctx.held and any(m.builds for m in modules)
    with build_lock(ctx.lock_file) if (whole_lock and needs) else contextlib.nullcontext():
        for module in modules:
            if ctx.stop.is_set():
                break
            per_module = needs and module.builds and not whole_lock
            with build_lock(ctx.lock_file) if per_module else contextlib.nullcontext():
                run_one(module, ctx)


def _guarded(modules: list[Module], ctx: Context, whole_lock: bool) -> None:
    """A strand that ends with an unexpected error stops the other one; the summary then lists what did not run."""
    try:
        run_strand(modules, ctx, whole_lock)
    except Exception as error:  # noqa: BLE001 - reported, never a silent pass
        echo(f"strand stopped: {type(error).__name__}: {error}")
        ctx.stop.set()


def run_modules(chosen: list[Module], ctx: Context) -> None:
    """Runs the modules: two strands (non-building, building) or one serial strand."""
    for number, module in enumerate(chosen, 1):
        ctx.index[module.name] = f"{number}/{len(chosen)}"
    if ctx.serial:
        _guarded(chosen, ctx, whole_lock=False)
        return
    quick = [m for m in chosen if not m.builds]
    chain = [m for m in chosen if m.builds]
    threads = [threading.Thread(target=_guarded, args=(modules, ctx, whole), daemon=True)
               for modules, whole in ((quick, False), (chain, True)) if modules]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
