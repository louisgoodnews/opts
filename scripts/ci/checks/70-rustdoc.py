#!/usr/bin/env python3
# desc: API documentation with warnings as errors
# group: build
# mirrors: ci.yml: check / Rustdoc without warnings
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")
ci.step("cargo doc", "cargo doc --workspace --no-deps", env={"RUSTDOCFLAGS": "-D warnings"})

ci.done()
