"""A cross-process lock that works on Linux, macOS and Windows: builds run one at a time.

The lock is an OS file lock on `lock_file`. POSIX uses fcntl.flock; Windows uses msvcrt.locking.
Both are released by the OS when the process exits, so a crashed build never leaves a stale lock.
"""
from __future__ import annotations

import contextlib
import os
import pathlib
import time
from typing import Iterator


@contextlib.contextmanager
def build_lock(lock_file: pathlib.Path, poll_seconds: float = 2.0) -> Iterator[None]:
    lock_file.parent.mkdir(parents=True, exist_ok=True)
    handle = open(lock_file, "a+b")  # noqa: SIM115 - held open for the lifetime of the lock
    try:
        _acquire(handle, poll_seconds)
        yield
    finally:
        _release(handle)
        handle.close()


def _acquire(handle, poll_seconds: float) -> None:
    if os.name == "nt":
        import msvcrt

        while True:
            try:
                handle.seek(0)
                msvcrt.locking(handle.fileno(), msvcrt.LK_NBLCK, 1)
                return
            except OSError:
                time.sleep(poll_seconds)
    import fcntl

    fcntl.flock(handle.fileno(), fcntl.LOCK_EX)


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
