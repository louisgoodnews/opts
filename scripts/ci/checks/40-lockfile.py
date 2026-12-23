#!/usr/bin/env python3
# desc: Cargo.lock matches the manifests
# group: fast
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")
ci.step("cargo metadata --locked", "cargo metadata --locked --format-version 1", quiet=True)

ci.done()
