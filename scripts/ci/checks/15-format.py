#!/usr/bin/env python3
# desc: Rust formatting (rustfmt)
# group: fast
# mirrors: ci.yml: check / Check formatting
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")
ci.step("cargo fmt", "cargo fmt --all -- --check")

ci.done()
