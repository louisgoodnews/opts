#!/usr/bin/env python3
# desc: Clippy with warnings as errors, all targets and features
# group: build
# mirrors: ci.yml: check / Run Clippy
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")
# Whole workspace (CI_PACKAGES unset): `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
ci.step("cargo clippy", ["cargo", "clippy", *ci.scope(), "--all-targets", "--all-features", "--", "-D warnings"])

ci.done()
