#!/usr/bin/env python3
# desc: Known vulnerabilities in dependencies (needs network)
# group: extra
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("cargo-deny", "cargo install --locked cargo-deny")
ci.step("advisories", "cargo deny check advisories")

ci.done()
