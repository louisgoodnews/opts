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
    if target == ci.host_target():  # without --target, so the result of the clippy module is reused
        ci.step(f"clippy for {target} (this system)",
                "cargo clippy --workspace --all-targets --all-features -- -D warnings")
        continue
    # C code is not compiled, so no foreign SDK is needed: see crosstools.py.
    ci.step(f"clippy for {target}",
            f"cargo clippy --workspace --all-targets --all-features --target {target} -- -D warnings",
            env=crosstools.environment(target))

ci.done()
