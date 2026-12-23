#!/usr/bin/env python3
# desc: Shell script lint (shellcheck)
# group: extra
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("shellcheck", "https://www.shellcheck.net")
ci.step("shellcheck", ["shellcheck", "-x", "-S", "warning", *ci.shell_scripts()])

ci.done()
