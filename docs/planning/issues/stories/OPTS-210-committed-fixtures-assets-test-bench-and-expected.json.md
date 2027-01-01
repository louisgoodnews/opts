---
id: OPTS-210
type: story
title: "Committed fixtures `assets/test/bench/` and `expected.json`"
status: blocked
resolution: null
priority: low
severity: null
milestone: M-0201
epic: OPTS-200
blocked_by: [OPTS-208]
relates_to: []
commits: []
labels: []
created: 2026-12-25
updated: 2026-12-31
---

# OPTS-210: Committed fixtures `assets/test/bench/` and `expected.json`

| Field | Value |
| :--- | :--- |
| **Priority** | P3 |
| **Milestone** | [M-0201](../../../src/roadmap/phase-21/M-0201.md) |
| **Epic** | [OPTS-200](../epics/OPTS-200-blender-agent-toolkit-epic.md) |
| **Status** | blocked (2026-12-27, branch `agent/blender-chain`): the fixtures must come from the kit's glTF export, which is OPTS-208 step 2 and is not on master; no Blender binary is on PATH. Chain stopped here; see [hand-back](../../../dev/research/blender-chain-handback.md). |
| **Area** | agent tooling, Blender, content authoring |
| **Strategy item** | S4 in [206-strategy.md](../../../dev/research/blender-toolkit/206-strategy.md), section 6 |

## Summary

Committed fixtures `assets/test/bench/` and `expected.json`. This is one step of the first vertical slice (one static bench) in the strategy report. It does not start until its dependency is decided or done.

## Depends on

- OPTS-208, OPTS-209 and D5 (platform gate)

## Acceptance criteria

- AT3 and AT8 pass; `expected.json` changes only in the same commit as its fixture.
- The module or tool follows the rules in `CLAUDE.md` (agent worktree, one build at a time, no attribution in commits or PRs).

## Clean-room note

Blender and its add-ons are GPL: the SDK calls a user-installed binary and never bundles it (research [204](../../../dev/research/blender-toolkit/204-sdk-packaging-and-safety.md)). No OMSI binary or asset is used (ADR-0002).

## Decision brief (2026-12-31)

**Question 1: Where do the committed fixtures come from?** AT8 says the fixtures come only from the kit's script, and the ticket says the fixtures must come from the glTF export (OPTS-208 step 2), which is not on master. No Blender binary is on this machine (ticket).
- A. Run the kit on a machine with Blender 4.x and commit its output, with `expected.json` in the same commit. Benefit: meets AT8. Cost: owner or tester time. Risk: none.
- B. Hand-written glTF fixtures. Benefit: no Blender needed. Cost: breaks AT8 as written. Risk: high; the fixture stops testing the kit.
- C. Install Blender in the Linux sandbox as a user-installed binary (D2). Benefit: no owner time. Cost: the download may be blocked (unverified). Risk: licence care.

*Recommendation: A now, C if it is possible.* Not B. *If deferred:* OPTS-210 stays blocked, and so do AT3 and AT8.

D5 (Linux first) is accepted (`206-strategy.md` line 210); no question remains on the platform.

**Evidence read:** `OPTS-210` Status, Depends on and Acceptance; `206-strategy.md` section 9 (lines 206 to 212).

**Owner needs:** a Blender 4.x run (the same as OPTS-208 Q1), or a decision to allow C.
