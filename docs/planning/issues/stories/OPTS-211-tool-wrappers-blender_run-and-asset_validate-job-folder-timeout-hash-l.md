---
id: OPTS-211
type: story
title: "Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log"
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

# OPTS-211: Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | open: no branch or commit yet; owner decisions D1 to D7 answered 2026-12-25 (strategy section 9); start in order. |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S5 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Tool wrappers `blender_run` and `asset_validate`: job folder, timeout, hash log. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- OPTS-207, OPTS-208

## Acceptance criteria

- AT5 passes on Linux.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).

## Decision brief (2026-12-31)

**Question 1: Where does a job folder live, and what is the timeout?** The ticket names "job folder" and "timeout" but gives neither a location nor a value. The dependency OPTS-207 is `done`; OPTS-208 is `in-progress`.
- A. Job folders under the project scratch folder (CLAUDE.md §3 forbids `/tmp` for scratch). Benefit: consistent with project rules; not in the repository. Cost: the folder must exist on each machine. Risk: low.
- B. Job folders inside the repository. Benefit: visible. Cost: clutter and accidental commits. Risk: medium.

For the timeout: (A) one default value set by the owner, with a per-job override; (B) no timeout. *Recommendation:* A for both; the default value is the owner's to set. *If deferred:* the wrappers cannot be written with a fixed limit; AT5 stays open.

**Evidence read:** `OPTS-211` Depends on and Acceptance; `CLAUDE.md` §3 (in the repository's rules file, read at session start).

**Owner needs:** the timeout value, or acceptance of a default.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Job folders go into the project scratch folder; the default timeout is 300 s, with an override per job; see [0097](../../../decisions/0097-owner-decisions-2027-01-02-anima-editor-and-assets.md).
