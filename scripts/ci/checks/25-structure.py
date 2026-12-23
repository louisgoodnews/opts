#!/usr/bin/env python3
# desc: File and function limits, OMSI boundary
# group: fast
# mirrors: ci.yml: docs-links (ratchets), check / Size report
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.step("structure ratchets", "python3 scripts/structure_audit.py check")
ci.step("OMSI boundary", "python3 scripts/omsi_uses.py --check")
ci.step("size report", "python3 scripts/size_check.py")

ci.done()
