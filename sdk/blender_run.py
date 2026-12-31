"""Run a user-installed Blender in a fresh job folder, with a hard timeout and a SHA-256 hash log.

Blender is never bundled (decision D2): the executable is given by path and checked with
``blender_detect.locate``. The child starts in its own process group; on timeout the whole
group is killed, so no grandchild outlives the run. Outputs are taken from the job's ``out/``
folder only, after the run. Standard library only.

    python3 sdk/blender_run.py --blender <path> --script <file.py> --job-root <dir> \\
        [--input FILE ...] [--timeout SECONDS] -- [script args]

Exit codes: the child's exit code; 124 when the timeout fired (as timeout(1) does); 2 for usage
or a missing executable; 3 when an output is a symlink or a special file.
"""
import argparse
import json
import os
import signal
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import blender_detect as bd  # noqa: E402
from job_folder import OUT_NAME, HashLog, UnsafeOutputError, new_job  # noqa: E402

DEFAULT_TIMEOUT = 600.0
TIMEOUT_EXIT = 124
TAIL_BYTES = 65536


def build_command(executable, script, out_dir, script_args=()):
    """Return the argument list: Blender in background mode, running ``script`` with its args."""
    return [str(executable), "-b", "--factory-startup", "--python-exit-code", "1",
            "--python", str(script), "--", "--out", str(out_dir), *script_args]


def _kill_group(proc):
    """Kill the child's process group (POSIX); fall back to the child alone elsewhere."""
    if hasattr(os, "killpg"):
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except ProcessLookupError:
            pass
    else:
        proc.kill()


def run_child(command, cwd, timeout, stdout_path, stderr_path):
    """Run ``command`` with output to files; return ``(exit_code, timed_out)``."""
    with open(stdout_path, "wb") as out, open(stderr_path, "wb") as err:
        proc = subprocess.Popen(command, cwd=cwd, stdin=subprocess.DEVNULL, stdout=out,
                                stderr=err, start_new_session=True)
        try:
            return proc.wait(timeout=timeout), False
        except subprocess.TimeoutExpired:
            _kill_group(proc)
            proc.wait()
            return proc.returncode, True


def _tail(path):
    """The last ``TAIL_BYTES`` of a log file, decoded with replacement characters."""
    with open(path, "rb") as handle:
        handle.seek(0, os.SEEK_END)
        handle.seek(max(0, handle.tell() - TAIL_BYTES))
        return handle.read().decode("utf-8", errors="replace")


def run_blender(blender, script, job_root, inputs=(), timeout=DEFAULT_TIMEOUT, script_args=()):
    """Run one Blender job and return its result record (see the module docstring).

    Raises ``blender_detect.BlenderNotFoundError`` for a bad path and
    :class:`job_folder.UnsafeOutputError` when ``out/`` holds a symlink. The job folder is
    kept in both cases, with its hash log, for inspection.
    """
    if not timeout > 0:
        raise ValueError("timeout must be greater than zero")
    executable = bd.locate(blender)
    job = new_job(job_root)
    log = HashLog(job)
    script_path = Path(script).resolve()
    log.record("executable", executable)
    log.record("script", script_path)
    for item in inputs:
        log.record("input", Path(item).resolve())
    started = time.monotonic()
    command = build_command(executable, script_path, job / OUT_NAME, script_args)
    exit_code, timed_out = run_child(command, job, timeout, job / "stdout.log", job / "stderr.log")
    seconds = round(time.monotonic() - started, 3)
    outputs = log.record_outputs()
    return {"job_dir": str(job), "exit_code": exit_code, "timed_out": timed_out,
            "seconds": seconds, "outputs": outputs, "hash_log": str(log.path),
            "stdout_tail": _tail(job / "stdout.log"), "stderr_tail": _tail(job / "stderr.log")}


def _parser():
    """The command-line interface."""
    parser = argparse.ArgumentParser(description="Run a Blender script in a job folder.")
    parser.add_argument("--blender", required=True, help="path to the Blender executable")
    parser.add_argument("--script", required=True, help="Python file that Blender runs")
    parser.add_argument("--job-root", required=True, help="folder that receives job folders")
    parser.add_argument("--input", action="append", default=[], help="input file to hash")
    parser.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT, help="seconds")
    parser.add_argument("script_args", nargs="*", help="arguments after -- for the script")
    return parser


def _exit_code(result):
    """Map a result record to the process exit code."""
    if result["timed_out"]:
        return TIMEOUT_EXIT
    return result["exit_code"]


def main(argv=None):
    """Entry point; prints the result record as JSON and returns the exit code."""
    args = _parser().parse_args(argv)
    try:
        result = run_blender(args.blender, args.script, args.job_root, args.input,
                             args.timeout, args.script_args)
    except (bd.BlenderError, ValueError) as error:
        print(f"blender_run: {error}", file=sys.stderr)
        return 2
    except UnsafeOutputError as error:
        print(f"blender_run: {error}", file=sys.stderr)
        return 3
    print(json.dumps(result, indent=2, sort_keys=True))
    return _exit_code(result)


if __name__ == "__main__":
    sys.exit(main())
