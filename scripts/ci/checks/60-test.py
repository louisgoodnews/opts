#!/usr/bin/env python3
# desc: The full test suite; every failing binary is listed
# group: build
# mirrors: ci.yml: check / Run tests
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")
ci.step("cargo test", "cargo test --workspace --all-features --no-fail-fast")

ci.done()
