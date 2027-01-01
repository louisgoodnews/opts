#!/usr/bin/env python3
# desc: The full test suite; every failing binary is listed
# group: build
# mirrors: ci.yml: check / Run tests
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")
# Whole workspace (CI_PACKAGES unset): `cargo test --workspace --all-features --no-fail-fast`.
# CI_TEST_NO_RUN=1 (the commit tier, OPTS-235) builds the test binaries of the selected packages and runs nothing.
no_run = ["--no-run"] if os.environ.get("CI_TEST_NO_RUN") == "1" else []
ci.step("cargo test", ["cargo", "test", *ci.scope(), "--all-features", "--no-fail-fast", *no_run])

ci.done()
