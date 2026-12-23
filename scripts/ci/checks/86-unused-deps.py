#!/usr/bin/env python3
# desc: Unused dependencies (cargo-machete)
# group: extra
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo-machete", "cargo install --locked cargo-machete")
ci.step("cargo machete", "cargo machete")

ci.done()
