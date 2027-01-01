"""Helpers for the check modules in scripts/ci/checks/ (Linux, macOS and Windows).

A module calls `need`, `step` and, as its last line, `done`. Its exit code is 0 for pass, `SKIP`
when it could not check (a tool is missing), anything else for fail. See scripts/ci/README.md.
"""
import os
import shlex
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SKIP = 77
_failed: list[str] = []

os.chdir(ROOT)


def log(text: str) -> None:
    print(f"[{time.strftime('%H:%M:%S', time.gmtime())}] {text}", flush=True)


def _command(command) -> list[str]:
    """The argument list of a command; `python3` is this Python, as Windows has no such name."""
    args = shlex.split(command) if isinstance(command, str) else [str(a) for a in command]
    return [sys.executable, *args[1:]] if args[0] == "python3" else args


def run(command, env=None, quiet=False) -> int:
    """Runs a command and returns its exit code; 127 when it cannot be started."""
    args = _command(command)
    log(f"  run: {' '.join([*(f'{k}={v!r}' for k, v in (env or {}).items()), *map(shlex.quote, args)])}")
    try:
        return subprocess.run(args, env={**os.environ, **(env or {})}, check=False,
                              stdout=subprocess.DEVNULL if quiet else None).returncode
    except OSError as error:
        log(f"  cannot start {args[0]}: {error}")
        return 127


def output(command) -> str:
    """The stripped standard output of a command, or an empty string when it fails."""
    try:
        done = subprocess.run(_command(command), capture_output=True, text=True, encoding="utf-8",
                              errors="replace", check=False)
    except OSError:
        return ""
    return done.stdout.strip() if done.returncode == 0 else ""


def scope() -> list[str]:
    """Cargo package arguments of this run: `--workspace`, or `-p NAME` for each package that
    `local_ci.py --changed` selected (CI_PACKAGES). Unset or `*` means the whole workspace (OPTS-232)."""
    packages = [p for p in os.environ.get("CI_PACKAGES", "*").split(",") if p]
    if not packages or packages == ["*"]:
        return ["--workspace"]
    return [arg for name in packages for arg in ("-p", name)]


def step(name: str, action, env=None, quiet=False) -> bool:
    """Runs one check and logs the command, the exit code and the duration.

    `action` is a command (text or list) or a function that returns an exit code. A failure is
    remembered and the module goes on, so one run shows every failure.
    """
    log(f"STEP  {name}")
    log(f"  cwd: {Path.cwd()}")
    start = time.monotonic()
    code = action() if callable(action) else run(action, env, quiet)
    log(f"  {'ok  ' if code == 0 else 'FAIL'} {name} (exit {code}, {time.monotonic() - start:.0f} s)")
    if code != 0:
        _failed.append(name)
    return code == 0


def need(tool: str, install: str, required: bool = False) -> None:
    """Skips the whole module when the tool is not installed; with `required`, fails it instead."""
    if not shutil.which(tool):
        if required:
            fail(f"{tool} is not installed. Install: {install}")
            done()
        skip(f"{tool} is not installed. Install: {install}")
    version = subprocess.run([tool, "--version"], capture_output=True, text=True, encoding="utf-8",
                             errors="replace", check=False)
    log(f"tool  {tool}: {((version.stdout or version.stderr).splitlines() or ['?'])[0]}")


def fail(reason: str) -> None:
    """Remembers a failure that is not a command."""
    log(f"  FAIL {reason}")
    _failed.append(reason)


def skip(reason: str) -> None:
    """Ends the module: it did not check what it should."""
    log(f"SKIP  {reason}")
    sys.exit(SKIP)


def done() -> None:
    """Last line of every module; fails when a step failed."""
    log(f"RESULT fail: {', '.join(_failed)}" if _failed else "RESULT pass")
    sys.exit(1 if _failed else 0)


def host_target() -> str:
    """The Rust target of this machine, for example `x86_64-unknown-linux-gnu`."""
    lines = output(["rustc", "-vV"]).splitlines()
    return next((line[6:] for line in lines if line.startswith("host: ")), "")


def find_bash() -> str:
    """The path of bash. On Windows the one of Git: `bash` on the PATH may start WSL instead."""
    if os.name != "nt":
        return shutil.which("bash") or ""
    git = output(["git", "--exec-path"])  # .../Git/mingw64/libexec/git-core
    path = Path(git).parents[2] / "bin" / "bash.exe" if git else Path()
    return str(path) if path.is_file() else ""


def shell_scripts() -> list[str]:
    """Every shell script, new files included."""
    return output(["git", "ls-files", "-co", "--exclude-standard", "*.sh", "scripts/pre-commit"]).splitlines()
