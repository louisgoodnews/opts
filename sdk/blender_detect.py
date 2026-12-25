#!/usr/bin/env python3
"""Find a user-installed Blender, read its version and check it against the supported range.

OPTS never bundles Blender (decision D2) and is not bound to one version (D3): the executable
comes from an explicit path or from the ``OPTS_BLENDER`` environment variable, and the range
lives in ``blender_range.json`` beside this file. Standard library only.
"""
import hashlib
import json
import os
import re
import subprocess
from pathlib import Path

ENV_VAR = "OPTS_BLENDER"
RANGE_FILE = Path(__file__).resolve().parent / "blender_range.json"
TIMEOUT_SECONDS = 60
_VERSION_LINE = re.compile(r"^Blender (\d+)\.(\d+)(?:\.(\d+))?(?![.\w])", re.MULTILINE)


class BlenderError(Exception):
    """Base class of all detection errors. Messages never contain the executable's path."""


class BlenderNotFoundError(BlenderError):
    """No path was given, or it does not name a file that can be run."""


class BlenderTimeoutError(BlenderError):
    """``--version`` did not finish within the timeout."""


class BlenderVersionUnparsableError(BlenderError):
    """``--version`` failed or printed no ``Blender X.Y[.Z]`` line."""


class BlenderUnsupportedVersionError(BlenderError):
    """The version was read but lies outside the supported range."""


def locate(path=None):
    """Return the executable from ``path``, else from ``OPTS_BLENDER``."""
    candidate = path or os.environ.get(ENV_VAR)
    if not candidate:
        raise BlenderNotFoundError(f"no Blender path given and {ENV_VAR} is not set")
    resolved = Path(candidate).resolve()
    if not resolved.is_file() or not os.access(resolved, os.X_OK):
        raise BlenderNotFoundError("the Blender path is not an executable file")
    return resolved


def read_version(executable, timeout=TIMEOUT_SECONDS):
    """Run ``executable --version`` and return ``(major, minor, patch)``."""
    try:
        done = subprocess.run(
            [str(executable), "--version"], capture_output=True, text=True,
            errors="replace", timeout=timeout, stdin=subprocess.DEVNULL, check=False)
    except subprocess.TimeoutExpired:
        raise BlenderTimeoutError(f"--version did not finish in {timeout} s") from None
    except OSError as error:
        raise BlenderNotFoundError(f"Blender cannot be started: {error.strerror}") from None
    match = _VERSION_LINE.search(done.stdout)
    if done.returncode != 0 or match is None:
        raise BlenderVersionUnparsableError(
            f"no version in the --version output (exit code {done.returncode})")
    return tuple(int(part or 0) for part in match.groups())


def load_range(range_file=RANGE_FILE):
    """Return ``(min, max_exclusive)`` as version tuples from the data file."""
    data = json.loads(Path(range_file).read_text(encoding="utf-8"))
    return tuple(tuple(int(part) for part in data[key].split("."))
                 for key in ("min", "max_exclusive"))


def detect(path=None, range_file=RANGE_FILE, timeout=TIMEOUT_SECONDS):
    """Return the manifest record ``{blender_version, supported, path_hash}``.

    Raises a :class:`BlenderError` subclass, including for an unsupported version, so a
    returned record always has ``supported`` true. ``path_hash`` is the SHA-256 of the
    resolved path: it tells installs apart without recording the path itself.
    """
    executable = locate(path)
    version = read_version(executable, timeout)
    low, high = load_range(range_file)
    text = ".".join(map(str, version))
    if not low <= version < high:
        bounds = [".".join(map(str, bound)) for bound in (low, high)]
        raise BlenderUnsupportedVersionError(
            f"Blender {text} is not supported (need >= {bounds[0]} and < {bounds[1]})")
    return {
        "blender_version": text,
        "supported": True,
        "path_hash": hashlib.sha256(os.fsencode(str(executable))).hexdigest(),
    }
