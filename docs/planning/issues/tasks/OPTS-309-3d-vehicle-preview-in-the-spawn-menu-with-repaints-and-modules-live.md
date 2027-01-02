---
id: OPTS-309
type: task
title: "3D vehicle preview in the spawn menu, with repaints and modules live"
status: backlog
resolution: null
priority: low
severity: null
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-309: 3D vehicle preview in the spawn menu, with repaints and modules live
## Description

Requested on 2026-12-09 by the owner. Measure the render cost first, then decide whether it fits the spawn menu.

## Done when

- [ ] The render cost of a 3D preview is measured and recorded in the issue.
- [ ] The owner decides whether the preview goes into the spawn menu, and the decision is recorded.

## Decision brief (2026-12-31)

**Question 1. Does a 3D vehicle preview belong in the spawn menu, with repaints and modules live?**

**Facts.** The owner asked on 2026-12-09; the ticket says to measure the render cost first. The rail-consist spawn item M-0106 lists "3D preview" as out of scope (`docs/src/roadmap/phase-10/M-0106.md:23`). No measurement exists in the repository (unverified by search of the ticket; none was run here).

**Options**
1. *Static thumbnails rendered once per vehicle (and cached).* Benefit: cheap; no live render cost. Cost: no repaint or module preview. Risk: low.
2. *Live 3D preview in the spawn menu.* Benefit: repaints and modules visible before spawning. Cost: a second render target and per-change re-render; the cost is unknown until measured. Risk: frame-time drop while the menu is open.
3. *On-demand 3D preview behind a button.* Benefit: the cost is paid only when asked. Cost: one extra click. Risk: low.

**Recommendation: measure first** (a frame-time number with the menu open, on the lab machine). If the measured cost is small, option 2; otherwise option 3. Option 1 if neither fits.

**If the owner defers:** the spawn menu stays text-only; no cost is known.

**What the owner provides:** a machine with a GPU and OMSI for the measurement, or approval for the agent to run the measurement on one vehicle; then a choice among 1, 2 and 3.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Measure first. Small cost: live preview. Otherwise a preview behind a button. If neither fits: thumbnails; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
