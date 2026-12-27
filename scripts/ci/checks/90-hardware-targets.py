#!/usr/bin/env python3
# desc: Clippy of the hardware probe for the other platforms
# group: extra
# mirrors: ci.yml: hardware-targets
# builds: yes
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("rustup", "https://rustup.rs")
TARGETS = ("x86_64-unknown-linux-musl", "aarch64-unknown-linux-gnu", "x86_64-pc-windows-msvc",
           "aarch64-pc-windows-msvc", "aarch64-apple-darwin", "x86_64-apple-darwin")
missing = set(TARGETS) - set(ci.output(["rustup", "target", "list", "--installed"]).split())
if missing:
    ci.skip(f"targets are not installed. Install: rustup target add {' '.join(sorted(missing))}")
for target in TARGETS:
    ci.step(f"clippy {target}", f"cargo clippy -p opts-hardware --all-targets --target {target} -- -D warnings")

ci.done()
