---
id: OPTS-244
type: bug
title: "Gate summary says 0 skipped while tests were skipped"
status: done
resolution: completed
priority: high
severity: null
milestone: M-0052
epic: null
blocked_by: []
relates_to: [OPTS-226]
commits: [28693237]
labels: []
created: 2026-12-27
updated: 2026-12-31
---

# OPTS-244: Gate summary says 0 skipped while tests were skipped

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | [M-0052](../../../src/roadmap/phase-5/M-0052.md) |
| **Status** | done (2026-12-31, `28693237`): the summary names each module that skipped tests, with the files and counts. The two named files skip nothing in this Linux container; the line is proven by a test with a fake module. |
| **Area** | process and tooling |
| **Source** | gate runs on 2026-12-27 (OPTS-226 hand-back) |

## Summary

The docs gate run on `a26faa1e` reported `0 skipped` in its summary, but inside the run `test_blender_detect.py` skipped 6 tests and `test_linux_only.py` skipped 2. The runner counts modules, not the tests that a module skips, so a skip inside a module is invisible. A skip that checked nothing must be named (CLAUDE.md section 4).

## Acceptance criteria

- The summary counts skipped tests and names the module and the count.
- A test added to `scripts/test_local_ci.py` fails when a module skips without the summary showing it.
- The current two modules are either made to run or their skips are named in the summary.
