#!/usr/bin/env python3
"""Tests of `measure_gate.py` (M-0183): a load of 2 or more is refused with exit 3, a lower load
passes, the JSON line carries the load, thread count and lock states, a missing lock is `absent`,
and a present lock is reported with its size. The lock directories come from environment variables
pointing at a fixture, so no real lock is read.
Run: python3 scripts/test_measure_gate.py"""
import contextlib
import io
import json
import os
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path
from unittest import mock

# Scratch for temporary test folders: the benchmark area under HOME, never the system temp dir.
_SCRATCH = Path.home() / ".local/share/opts/benchmark/test-scratch"
_SCRATCH.mkdir(parents=True, exist_ok=True)

sys.path.insert(0, str(Path(__file__).resolve().parent))
import measure_gate as mg  # noqa: E402

NOW = datetime(2026, 12, 11, 12, 0, 0, tzinfo=timezone.utc)


def run(loads: tuple[float, float, float], *args: str) -> tuple[int, dict]:
    """Exit code and the parsed JSON line, with the load average mocked."""
    out = io.StringIO()
    err = io.StringIO()
    with mock.patch("os.getloadavg", create=True, return_value=loads), \
            mock.patch.object(mg, "uptime_line", return_value="fixture uptime"), \
            contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
        code = mg.main(list(args))
    return code, json.loads(out.getvalue().strip().splitlines()[0])


class Gate(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory(dir=_SCRATCH)
        self.dir = Path(self.tmp.name)
        self.env = mock.patch.dict(os.environ, {"OPTS_SCRATCH": str(self.dir / "opts"),
                                                "RUSTRIM_SCRATCH": str(self.dir / "rustrim")})
        self.env.start()
        (self.dir / "opts").mkdir()
        (self.dir / "rustrim").mkdir()

    def tearDown(self) -> None:
        self.env.stop()
        self.tmp.cleanup()

    def test_load_at_the_limit_is_refused(self) -> None:
        code, record = run((2.0, 1.0, 0.5))
        self.assertEqual(code, mg.EXIT_BUSY)
        self.assertEqual(code, 3)
        self.assertFalse(record["valid"])
        self.assertIn("invalid", record["verdict"])

    def test_load_above_the_limit_is_refused(self) -> None:
        code, record = run((3.5, 2.0, 1.0))
        self.assertEqual(code, 3)
        self.assertFalse(record["valid"])

    def test_load_below_the_limit_passes(self) -> None:
        code, record = run((1.9, 2.5, 3.0))
        self.assertEqual(code, mg.EXIT_OK)
        self.assertTrue(record["valid"])
        self.assertEqual(record["verdict"], "ok")

    def test_refusal_message_goes_to_stderr(self) -> None:
        err = io.StringIO()
        with mock.patch("os.getloadavg", create=True, return_value=(5.0, 5.0, 5.0)), \
                mock.patch.object(mg, "uptime_line", return_value=None), \
                contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
            self.assertEqual(mg.main([]), 3)
        self.assertIn("abort the run", err.getvalue())

    def test_record_carries_load_threads_uptime_and_locks(self) -> None:
        _, record = run((0.4, 0.3, 0.2))
        self.assertEqual(record["load"], {"1m": 0.4, "5m": 0.3, "15m": 0.2})
        self.assertEqual(record["uptime"], "fixture uptime")
        self.assertIn("timestamp", record)
        self.assertEqual(record["threads"], os.cpu_count())
        self.assertEqual(set(record["locks"]), {"game.lock", "heavy.lock"})

    def test_missing_locks_are_absent(self) -> None:
        _, record = run((0.1, 0.1, 0.1))
        self.assertEqual(record["locks"]["game.lock"]["state"], "absent")
        self.assertEqual(record["locks"]["heavy.lock"]["state"], "absent")

    def test_missing_folder_is_unknown_not_absent(self) -> None:
        with mock.patch.dict(os.environ, {"OPTS_SCRATCH": str(self.dir / "no-such-folder")}):
            _, record = run((0.1, 0.1, 0.1))
        self.assertEqual(record["locks"]["game.lock"]["state"], "unknown")

    def test_present_lock_is_reported_with_size_and_mtime(self) -> None:
        (self.dir / "opts" / "game.lock").write_bytes(b"abc")
        _, record = run((0.1, 0.1, 0.1))
        game = record["locks"]["game.lock"]
        self.assertEqual(game["state"], "present")
        self.assertEqual(game["bytes"], 3)
        self.assertIn("mtime", game)
        self.assertEqual(record["locks"]["heavy.lock"]["state"], "absent")

    def test_the_lock_is_only_read_not_taken(self) -> None:
        lock = self.dir / "opts" / "game.lock"
        lock.write_bytes(b"")
        before = lock.stat().st_mtime_ns
        run((0.1, 0.1, 0.1))
        self.assertTrue(lock.exists())
        self.assertEqual(lock.stat().st_mtime_ns, before)

    def test_a_system_without_load_average_is_not_called_idle(self) -> None:
        err = io.StringIO()
        with mock.patch.dict(os.__dict__), contextlib.redirect_stderr(err):
            os.__dict__.pop("getloadavg", None)
            self.assertEqual(mg.main([]), mg.EXIT_UNKNOWN)
        self.assertIn("no load average", err.getvalue())

    def test_custom_limit_is_used(self) -> None:
        code, record = run((1.5, 1.5, 1.5), "--max-load", "1.0")
        self.assertEqual(code, 3)
        self.assertEqual(record["max_load_1m"], 1.0)

    def test_lock_directory_defaults_to_the_nvme_scratch_folder(self) -> None:
        # Before the environment is cleared: on Windows it names the home folder.
        expected = Path(os.path.expanduser("~/nvme2n1/Dokumente/opts-scratch"))
        with mock.patch.dict(os.environ, {}, clear=True):
            self.assertEqual(mg.lock_dir("OPTS_SCRATCH"), expected)
            self.assertEqual(mg.SCRATCH_DEFAULT, expected)

    def test_environment_variable_overrides_the_default(self) -> None:
        with mock.patch.dict(os.environ, {"OPTS_SCRATCH": "/x/y"}, clear=True):
            self.assertEqual(mg.lock_dir("OPTS_SCRATCH"), Path("/x/y"))


if __name__ == "__main__":
    unittest.main()
