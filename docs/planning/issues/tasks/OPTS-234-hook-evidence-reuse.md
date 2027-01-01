---
id: OPTS-234
type: task
title: "Gate: reuse hook evidence for clippy, rustdoc and format when the tree is unchanged"
status: done
resolution: completed
priority: medium
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [ce3bcc24]
labels: []
created: 2026-12-27
updated: 2026-12-27
---

# OPTS-234: Gate: reuse hook evidence for clippy, rustdoc and format when the tree is unchanged

| **Priority** | P2 |
| **Milestone** | none |
| **Status** | done 2026-12-27 on `agent/gate-select`, commit `ce3bcc24`; hook not installed, so no evidence line yet |
| **Area** | CI tooling (`scripts/pre-commit`, `scripts/local_ci.py`) |
| **Source** | [gate optimisation research](../../../dev/research/gate-optimisation-2026-12-27.md), option H |

## Summary

The pre-commit hook already runs clippy, rustdoc and format on the index tree and writes evidence with the tree and HEAD hash. The merge gate could take that evidence for modules 15, 50 and 70 when the tree hash is the same. Saving: 50 to 815 s, 70 to 532 s, 15 to 167 s per merge.

## Acceptance criteria

- The merge gate accepts hook evidence only when the tree hash of the gated commit equals the evidence's tree hash; otherwise it runs the module.
- The hand-back names every module whose result came from evidence, with the evidence file.
- Test: a changed file invalidates the evidence (`scripts/test_local_ci.py`).
