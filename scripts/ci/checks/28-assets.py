#!/usr/bin/env python3
# desc: glTF fixtures: counts, bounds and the Khronos validator (needs Node.js, gltf-validator)
# group: fast
# mirrors: local only
"""Runs `scripts/asset_check.py` (OPTS-209). Counts and bounds need Python only and always run;
when the validator cannot run, the module skips and names the reason, and `--strict` fails."""
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

counts_ok = ci.step("counts and bounds", ["python3", "scripts/asset_check.py", "counts"])
done = subprocess.run([sys.executable, "scripts/asset_check.py", "validator"], check=False,
                      capture_output=True, text=True, encoding="utf-8", errors="replace")
print(done.stdout + done.stderr, end="", flush=True)
if done.returncode == ci.SKIP:
    reason = f"Khronos validator not run: {done.stdout.strip()}"
    # A skip would hide a failed step, so a failure stays a failure.
    if counts_ok:
        ci.skip(reason)
    ci.log(reason)
else:
    ci.step("Khronos validator", lambda: done.returncode)

ci.done()
