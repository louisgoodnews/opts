"""Local pull request lifecycle: open, advance, merge and reject, gated by the local CI.

GitHub's own checks are not consulted. The gate is `scripts/local_ci.py`, run on the exact commit
that will be merged. See scripts/prflow/README.md.
"""
