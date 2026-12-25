#!/usr/bin/env python3
"""Entry point of the local PR lifecycle. The logic is in scripts/prflow/; see its README.

Run from any worktree: python3 scripts/pr-lifecycle.py --help
"""
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

from prflow.cli import main  # noqa: E402

if __name__ == "__main__":
    sys.exit(main())
