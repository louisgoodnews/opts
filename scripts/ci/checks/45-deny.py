#!/usr/bin/env python3
# desc: Dependency licences, bans and sources (cargo-deny)
# group: fast
# mirrors: ci.yml: check / Dependency license and ban check
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo-deny", "cargo install --locked cargo-deny")
ci.step("cargo deny", "cargo deny check licenses bans sources")

ci.done()
