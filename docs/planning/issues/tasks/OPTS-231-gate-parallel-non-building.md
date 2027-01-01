---
id: OPTS-231
type: task
title: "Gate: run the non-building modules beside the build chain"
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

# OPTS-231: Gate: run the non-building modules beside the build chain

| **Priority** | P2 |
| **Milestone** | none |
| **Status** | done 2026-12-27 on `agent/gate-select`, commit `ce3bcc24` (merged to master in the same flow); measured in the hand-back |
| **Area** | CI tooling (`scripts/local_ci.py`) |
| **Source** | [gate optimisation research](../../../dev/research/gate-optimisation-2026-12-27.md), option L |

## Summary

`local_ci.py` runs every module in sequence. The modules that do not compile (10, 15, 20, 25, 30, 35, 40, 45, 80, 82, 84, 86, 88) can run in a second strand while the build chain (50 to 70, 90) holds the lock. Expected saving: about 200 to 300 s per gate, not yet measured.

## Acceptance criteria

- The build chain keeps the lock for its whole run; the second strand never builds.
- Each module keeps its own log; the summary is written after both strands finish.
- Measured before and after, same commit, in the hand-back. If the saving is below 60 s, the change is not merged.
