---
id: OPTS-213
type: story
title: "OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`)"
status: backlog
resolution: null
priority: low
severity: null
milestone: M-0201
epic: OPTS-200
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2027-01-02
---

# OPTS-213: OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`)

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | open: no branch or commit yet; owner decisions D1 to D7 answered 2026-12-25 (strategy section 9); start in order. |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S7 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

OPTS glTF importer rules in Rust (fixture test in `CARGO_TARGET_TMPDIR`). This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- OPTS-210 and D1; may move to a second slice

## Acceptance criteria

- The importer accepts the good fixture and rejects the scale-fault fixture with a named rule.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).

## Decision brief (2026-12-31)

**Question 1: Does the importer stay in slice 1, or move to slice 2?** The ticket says it "may move to a second slice". It depends on OPTS-210 (blocked) and D1 (accepted, glTF, `docs/dev/research/blender-toolkit/206-strategy.md` section 9, line 206). Its acceptance needs a good fixture and a scale-fault fixture, both from OPTS-210.
- A. Keep it in slice 1. Benefit: one complete slice with an OPTS-side check. Cost: slice 1 waits for OPTS-210, which waits for the Blender run. Risk: slice 1 stays late.
- B. Move it to slice 2. Benefit: slice 1 can close on the kit and validator alone. Cost: one more slice. Risk: the importer rules come later than the output they check.

*Recommendation: B.* The Blender run is the real blocker, and moving this item does not shorten it; it only keeps slice 1 from waiting on one more item. *If deferred:* OPTS-213 stays backlog; slice 1 still waits on the Blender run.

**Evidence read:** `OPTS-213` Depends on and Acceptance; `206-strategy.md` section 9 and section 6 (item S7, "May move to slice 2", verified by grep).

**Owner needs:** the slice placement (Q1).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: The importer moves to slice 2; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
