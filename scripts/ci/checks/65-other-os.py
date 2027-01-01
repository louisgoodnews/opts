#!/usr/bin/env python3
# desc: The whole workspace, checked for other operating systems
# group: os
# mirrors: ci.yml: windows / Check, hardware-targets
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

import os

import crosstools

# `--os` names the targets; without it (`--all`, `--only other-os`) every desktop system is meant.
asked = os.environ.get("CI_OS_TARGETS")
# A system named with `--os` must be checked: a missing tool fails the module then, it does not skip.
ci.need("cargo", "https://rustup.rs", required=bool(asked))
ci.need("rustup", "https://rustup.rs", required=bool(asked))
targets = asked.split(",") if asked else sorted(crosstools.OS_TARGETS.values())
installed = ci.output(["rustup", "target", "list", "--installed"]).split()
missing = [t for t in targets if t not in installed]
for target in missing:
    ci.log(f"target {target} is not installed. Install: rustup target add {target}")
if missing and asked:
    ci.fail(f"missing targets: {' '.join(missing)}")
elif missing:
    ci.skip("not every target is installed")
for target in targets:
    if target in missing:
        continue
    if target == ci.host_target():
        # This system is checked by 50-clippy with the same command: running it again only cost time (OPTS-230).
        ci.log(f"{target} is this system: checked by 50-clippy, not again here")
        continue
    # C code is not compiled, so no foreign SDK is needed: see crosstools.py.
    ci.step(f"clippy for {target}",
            f"cargo clippy {' '.join(ci.scope())} --all-targets --all-features --target {target} -- -D warnings",
            env=crosstools.environment(target))

ci.done()
