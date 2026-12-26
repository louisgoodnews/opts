#!/usr/bin/env python3
# desc: Rust formatting (rustfmt), one package at a time
# group: fast
# mirrors: ci.yml: check / Check formatting (`cargo fmt --all -- --check`, one call on Linux)
#
# `cargo fmt --all` passes every source file to one rustfmt call, which exceeds the Windows
# command-line limit (os error 206). Each workspace package is checked on its own instead; the
# packages are exactly the workspace members, so the coverage is the same as `--all`.
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo", "https://rustup.rs")

metadata = ci.output("cargo metadata --no-deps --format-version 1")
if not metadata:
    ci.fail("cargo metadata produced no output; the packages cannot be listed")
    ci.done()

packages = sorted(package["name"] for package in json.loads(metadata)["packages"])
if not packages:
    ci.fail("cargo metadata listed no workspace packages")
    ci.done()

for package in packages:
    ci.step(f"cargo fmt -p {package}", ["cargo", "fmt", "-p", package, "--", "--check"])

ci.done()
