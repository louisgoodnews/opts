#!/usr/bin/env python3
# desc: Tests of the project's own Python scripts
# group: fast
# mirrors: ci.yml: docs-links / test_structure_audit.py
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

for test in sorted(Path("scripts").glob("test_*.py")):
    ci.step(test.name, ["python3", test.as_posix()])

ci.done()
