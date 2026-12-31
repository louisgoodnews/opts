"""A cross-process lock that works on Linux, macOS and Windows: builds run one at a time.

The lock is an OS file lock on `lock_file`. POSIX uses fcntl.flock; Windows uses msvcrt.locking.
Both are released by the OS when the process exits, so a crashed build never leaves a stale lock.
`build_lock_file` names the shared file of a repository: every worktree of it uses the same one.
"""
from __future__ import annotations

import contextlib
import os
import pathlib
import subprocess
import time
from typing import Callable, Iterator


def build_lock_file(repo: pathlib.Path) -> pathlib.Path:
    """The lock that runs builds one at a time: OPTS_BUILD_LOCK, else prflow's file in the git common dir of `repo`."""
    if os.environ.get("OPTS_BUILD_LOCK"):
        return pathlib.Path(os.environ["OPTS_BUILD_LOCK"])
    common = _git_common_dir(repo)
    return (common or repo / ".git") / "prflow" / "build.lock"


def _git_common_dir(repo: pathlib.Path) -> pathlib.Path | None:
    """The git common directory of `repo` (shared by its worktrees), or None outside a repository."""
    try:
        done = subprocess.run(
            ["git", "-C", str(repo), "rev-parse", "--path-format=absolute", "--git-common-dir"],
            capture_output=True, text=True, encoding="utf-8", errors="replace", check=False)
    except OSError:
        return None
    found = done.stdout.strip()
    return pathlib.Path(found) if done.returncode == 0 and found else None


@contextlib.contextmanager
def build_lock(lock_file: pathlib.Path, poll_seconds: float = 2.0,
               on_wait: Callable[[], None] | None = None) -> Iterator[None]:
    """Holds the lock for the body. `on_wait` is called once, only when another holder must be waited for."""
    lock_file.parent.mkdir(parents=True, exist_ok=True)
    handle = open(lock_file, "a+b")  # noqa: SIM115 - held open for the lifetime of the lock
    try:
        _acquire(handle, poll_seconds, on_wait)
        yield
    finally:
        _release(handle)
        handle.close()


def _acquire(handle, poll_seconds: float, on_wait: Callable[[], None] | None) -> None:
    if _try_lock(handle):
        return
    if on_wait is not None:
        on_wait()
    if os.name == "nt":
        while not _try_lock(handle):
            time.sleep(poll_seconds)
        return
    import fcntl

    fcntl.flock(handle.fileno(), fcntl.LOCK_EX)


def _try_lock(handle) -> bool:
    """One attempt that does not wait: True when the lock is now held by this handle."""
    try:
        if os.name == "nt":
            import msvcrt

            handle.seek(0)
            msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl

            fcntl.flock(handle.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        return True
    except OSError:
        return False


def _release(handle) -> None:
    try:
        if os.name == "nt":
            import msvcrt

            handle.seek(0)
            msvcrt.locking(handle.fileno(), msvcrt.LK_UNLCK, 1)
        else:
            import fcntl

            fcntl.flock(handle.fileno(), fcntl.LOCK_UN)
    except OSError:
        pass  # the OS releases the lock when the file is closed
