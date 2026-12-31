"""Job folders for Blender runs: a fresh folder per run, a writable ``out/`` and a SHA-256 hash log.

Every input, output and checked file of a run is appended to ``hash-log.jsonl`` in the job
folder as one JSON line: role, path, byte count and SHA-256. Standard library only.
"""
import hashlib
import json
import uuid
from datetime import datetime, timezone
from pathlib import Path

LOG_NAME = "hash-log.jsonl"
OUT_NAME = "out"
_CHUNK = 1 << 20


class UnsafeOutputError(Exception):
    """An output path is a symlink or another entry that is not a plain file or folder."""


def sha256_file(path):
    """Return the SHA-256 hex digest of a regular file, read in chunks."""
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for chunk in iter(lambda: handle.read(_CHUNK), b""):
            digest.update(chunk)
    return digest.hexdigest()


def new_job(root):
    """Create and return a fresh job folder below ``root``, with an empty ``out/`` folder."""
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    job = Path(root) / f"job-{stamp}-{uuid.uuid4().hex[:8]}"
    (job / OUT_NAME).mkdir(parents=True)
    return job


class HashLog:
    """Appends one JSON line per file to the hash log of one job folder."""

    def __init__(self, job):
        self.job = Path(job)
        self.path = self.job / LOG_NAME

    def record(self, role, path, **extra):
        """Hash ``path`` (a regular file), append its entry and return the entry."""
        target = Path(path)
        entry = {"role": role, "path": str(target), "bytes": target.stat().st_size,
                 "sha256": sha256_file(target), **extra}
        with open(self.path, "a", encoding="utf-8") as handle:
            handle.write(json.dumps(entry, sort_keys=True) + "\n")
        return entry

    def record_outputs(self):
        """Hash every file under ``out/``; refuse symlinks and special entries.

        Raises :class:`UnsafeOutputError` before any entry of a symlink is written.
        Returns the entries of the regular files, sorted by path.
        """
        out = self.job / OUT_NAME
        entries = sorted(out.rglob("*"))
        for item in entries:
            if item.is_symlink() or not (item.is_file() or item.is_dir()):
                raise UnsafeOutputError(f"refused output entry: {item.name}")
        return [self.record("output", item) for item in entries if item.is_file()]
