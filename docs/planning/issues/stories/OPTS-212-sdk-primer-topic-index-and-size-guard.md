---
id: OPTS-212
type: story
title: "SDK primer, topic index and size guard"
status: done
resolution: completed
priority: low
severity: null
milestone: M-0201
epic: OPTS-200
blocked_by: []
relates_to: []
commits: [4d4f4665]
labels: []
created: 2026-12-25
updated: 2027-01-01
---

# OPTS-212: SDK primer, topic index and size guard

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | done: primer, index, topics and size guard in commit `4d4f4665` on master; verified 2027-01-01 (see Verification). |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S6 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

SDK primer, topic index and size guard. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- OPTS-208 and D1 (slice output target)

## Acceptance criteria

- [x] The always-loaded payload is at most 16 KB and one topic at most 60 KB; `20-docs` passes. (Verified: payload 4981 B of 16384 B; largest topic 1754 B of 61440 B; `20-docs` exit 0.)
- [x] The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs). (Verified: `scripts/sdk_size_check.py` and `scripts/test_sdk_size.py` are stdlib only and are run by `20-docs` and `30-script-tests`; the commit carries no attribution.)

## Verification

- Size guard: `python3 scripts/sdk_size_check.py` exit 0.
- Unit tests: `python3 -m unittest scripts/test_sdk_size.py` 8 tests, exit 0.
- `python3 scripts/check_links.py`: 0 broken links.
- `python3 scripts/ci/checks/20-docs.py`: RESULT pass.
- Files are under `sdk/` (primer, index, topics), not `docs/`. They are agent-facing and the size guard reads that path, so they were not copied into `docs/`.

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).

## Decision brief (2026-12-31)

**No open question found.** The slice output is decided: glTF only (D1, `docs/dev/research/blender-toolkit/206-strategy.md` section 9, line 206). The size limits in the acceptance criteria (16 KB always-loaded, 60 KB per topic) are stated in the ticket and trace to research 204 (not opened; unverified). They are limits to apply, not owner choices.

**Owner needs:** nothing for this ticket.

**Evidence read:** `OPTS-212` Depends on and Acceptance; `206-strategy.md` section 9 (line 206).
