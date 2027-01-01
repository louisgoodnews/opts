#!/usr/bin/env python3
# desc: Rust formatting (rustfmt --check over the workspace source files, in groups)
# group: fast
# mirrors: ci.yml: check / Check formatting (`cargo fmt --all -- --check`, one call on Linux)
#
# `cargo fmt --all` passes every source file to one rustfmt call, which exceeds the Windows
# command-line limit (os error 206), and one `cargo fmt -p` per package starts cargo once per
# package (OPTS-230). This module lists the target source files of the workspace members with
# cargo metadata (no build) and runs `rustfmt --check` on groups of them. Each group gets the
# edition of its package, as cargo fmt would pass it.
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

GROUP_SIZE = 60  # files per rustfmt call: keeps the command line far below the Windows limit

ci.need("cargo", "https://rustup.rs")
ci.need("rustfmt", "rustup component add rustfmt")

metadata = ci.output("cargo metadata --no-deps --format-version 1")
if not metadata:
    ci.fail("cargo metadata produced no output; the source files cannot be listed")
    ci.done()

by_edition: dict[str, set[str]] = {}
for package in json.loads(metadata)["packages"]:
    for target in package["targets"]:
        by_edition.setdefault(package["edition"], set()).add(target["src_path"])
if not by_edition:
    ci.fail("cargo metadata listed no workspace packages")
    ci.done()

for edition, paths in sorted(by_edition.items()):
    files = sorted(paths)
    for number, start in enumerate(range(0, len(files), GROUP_SIZE), 1):
        group = files[start:start + GROUP_SIZE]
        ci.step(f"rustfmt --check, edition {edition}, group {number} ({len(group)} files)",
                ["rustfmt", "--check", "--edition", edition, *group])

ci.done()
