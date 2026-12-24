#!/usr/bin/env python3
# desc: Unused dependencies (cargo-machete)
# group: extra
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

# 0.10 does not compile with the Rust version of the project (rust-toolchain, 1.97.1).
ci.need("cargo-machete", "cargo install --locked cargo-machete --version 0.9.2")
ci.step("cargo machete", "cargo machete")

ci.done()
