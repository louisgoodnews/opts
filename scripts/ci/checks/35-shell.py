#!/usr/bin/env python3
# desc: Shell script syntax
# group: fast
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

bash = ci.find_bash()
if not bash:
    ci.skip("bash is not installed (on Windows it comes with Git: https://git-scm.com)")
for script in ci.shell_scripts():
    ci.step(f"syntax {script}", [bash, "-n", script])

ci.done()
