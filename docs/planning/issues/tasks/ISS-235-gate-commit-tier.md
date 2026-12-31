---
id: ISS-235
type: task
title: "Gate: commit tier without tests, run before each commit"
status: in-progress
resolution: null
priority: high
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

# ISS-235: Gate: commit tier without tests, run before each commit

| Field | Value |
| :--- | :--- |
| **Priority** | P1 |
| **Milestone** | none |
| **Status** | in progress 2026-12-27: code in `ce3bcc24`; warm commit-tier timing open |
| **Area** | CI tooling (`scripts/local_ci.py`, `scripts/pre-commit`, `scripts/prflow/`) |
| **Source** | [gate optimisation research](../../../dev/research/gate-optimisation-2026-12-27.md), option D |

## Summary

A commit tier with the modules that do not run tests (10 to 50 and 70, as the pre-commit hook does) plus the test binaries of the changed crates (ISS-232). `advance` uses it instead of `--fast`, which compiles nothing. The merge gate stays full on the exact commit.

## Acceptance criteria

- `advance` runs the commit tier; `--fast` is no longer used as a gate.
- The merge gate (`merge`) is unchanged in what it requires; the commit tier never decides a merge alone.
- Measured per commit before and after, same change, in the hand-back.
