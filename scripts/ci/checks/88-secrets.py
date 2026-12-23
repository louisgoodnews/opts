#!/usr/bin/env python3
# desc: Secrets in the git history (gitleaks)
# group: extra
# mirrors: local only
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("gitleaks", "https://github.com/gitleaks/gitleaks")
ci.step("gitleaks", "gitleaks git --no-banner --redact")

ci.done()
