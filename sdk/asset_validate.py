"""Validate one exported asset before it leaves a job folder, and log its SHA-256.

The check only reads the file. With ``--job``, the file's hash entry is appended to that job's
``hash-log.jsonl``. Content types: ``glb`` (glTF 2.0 binary: magic, version 2, declared length
equal to the file size, first chunk is JSON). Standard library only.

    python3 sdk/asset_validate.py FILE --type glb [--job <job folder>]

Exit codes: 0 valid, 1 invalid (errors printed as JSON), 2 usage error.
"""
import argparse
import json
import struct
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from job_folder import HashLog  # noqa: E402

MAX_BYTES = 512 * 1024 * 1024
GLB_MAGIC = b"glTF"
_HEADER = struct.Struct("<4sII")
_CHUNK_HEAD = struct.Struct("<I4s")


def _check_glb(header, size):
    """Return the problems with the first 20 bytes of a GLB file of ``size`` bytes."""
    if len(header) < _HEADER.size + _CHUNK_HEAD.size:
        return ["file is shorter than the glTF header and first chunk head"]
    magic, version, length = _HEADER.unpack_from(header)
    errors = []
    if magic != GLB_MAGIC:
        errors.append("missing glTF magic")
    if version != 2:
        errors.append(f"glTF version {version} is not 2")
    if length != size:
        errors.append(f"header length {length} differs from file size {size}")
    _, chunk_type = _CHUNK_HEAD.unpack_from(header, _HEADER.size)
    if chunk_type != b"JSON":
        errors.append("first chunk is not JSON")
    return errors


CHECKS = {"glb": _check_glb}


def _file_problems(target):
    """Return the problems that stop the content check: symlink, missing, empty or too large."""
    if target.is_symlink():
        return ["symlinks are refused"]
    if not target.is_file():
        return ["no regular file at this path"]
    size = target.stat().st_size
    if size == 0:
        return ["file is empty"]
    if size > MAX_BYTES:
        return [f"file is larger than {MAX_BYTES} bytes"]
    return []


def validate(path, content_type, job=None):
    """Check ``path`` as ``content_type``; return a record with ``ok`` and ``errors``.

    Raises ``ValueError`` for an unknown content type. With ``job``, a regular file's SHA-256
    is appended to the job's hash log under the role ``validated``.
    """
    if content_type not in CHECKS:
        raise ValueError(f"unknown content type: {content_type}")
    target = Path(path)
    errors = _file_problems(target)
    if not errors:
        size = target.stat().st_size
        with open(target, "rb") as handle:
            errors = CHECKS[content_type](handle.read(_HEADER.size + _CHUNK_HEAD.size), size)
    record = {"path": str(target), "content_type": content_type,
              "ok": not errors, "errors": errors}
    if job is not None and target.is_file() and not target.is_symlink():
        entry = HashLog(job).record("validated", target, ok=not errors)
        record.update(sha256=entry["sha256"], bytes=entry["bytes"])
    return record


def main(argv=None):
    """Entry point; prints the record as JSON and returns 0 when valid, else 1."""
    parser = argparse.ArgumentParser(description="Validate one exported asset.")
    parser.add_argument("file")
    parser.add_argument("--type", required=True, choices=sorted(CHECKS))
    parser.add_argument("--job", default=None, help="job folder whose hash log gets the entry")
    args = parser.parse_args(argv)
    record = validate(args.file, args.type, args.job)
    print(json.dumps(record, indent=2, sort_keys=True))
    return 0 if record["ok"] else 1


if __name__ == "__main__":
    sys.exit(main())
