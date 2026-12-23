#!/usr/bin/env python3
# desc: The project book and the crate book
# group: build
# mirrors: deploy-docs.yml: build
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import cilib as ci  # noqa: E402

ci.need("mdbook", "cargo install --locked mdbook")
# The crate book writes into docs/book/crates, and the main book wipes docs/book: keep this order.
ci.step("project book", "mdbook build docs")
ci.step("crate book", "mdbook build docs/crates")

ci.done()
