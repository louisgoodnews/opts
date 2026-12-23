#!/usr/bin/env python3
# desc: Compilation of all targets with default features
# group: build
# mirrors: ci.yml: check / Check compilation
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")
ci.step("cargo check", "cargo check --workspace --all-targets")

ci.done()
