---
id: OPTS-293
type: task
title: "Coverage-preserving alpha mips and alpha-to-coverage"
status: in-progress
resolution: null
priority: high
severity: null
milestone: M-0059
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-293: Coverage-preserving alpha mips and alpha-to-coverage
## Description

Coverage-preserving mips are partly in place: the coverage mode of `generate_mip_chain` (`2e8e2338`) and the DXT chains (`23f669cd`). Tests verified passing on `master` on 2026-12-31 (`opts-bevy --lib texture::mips` 9/9).

Open: alpha-to-coverage.

## Done when

- [ ] Alpha-to-coverage is implemented.
- [ ] The alpha-to-coverage path has a test.

## Decision brief (2026-12-31)

**Question 1. Implement alpha-to-coverage for cutout materials, or stop at coverage-preserving mips?**
- *(a) Implement alpha-to-coverage.* Benefit: smoother, sort-free edges on foliage and fences. Cost: needs multisampling (MSAA) on the camera; the cost of that in the renderer is **unverified**. Risk: a visible change that needs a screenshot check; may not match OMSI, which is not the reference (`docs/src/roadmap/phase-8/M-0060.md:17`).
- *(b) Keep the coverage-preserving mips that exist.* Benefit: already in place (`opts-bevy/src/texture/mips.rs`, `2e8e2338`; DXT chains `23f669cd`). Cost: edges on cutouts stay as they are. Risk: none new.
- *(c) Drop alpha-to-coverage with a recorded reason.* Benefit: closes the item. Cost: one known visual gap. Risk: low.
- **Recommendation: (b) now**, and decide (a) vs (c) once the MSAA cost is measured. The ticket's done-when needs a test for the path, which only exists under (a).

**Evidence:** `docs/src/roadmap/phase-8/M-0059.md:7` (status: alpha-to-coverage, per-class cutoffs and coverage measurement not started); OPTS-293 front matter (in progress).

**Question 2.** Are per-class cutoffs in scope? Recommendation: defer them with (c), since the current single cutoff of 0.5 is applied only to textures that `looks_like_cutout` (M-0059.md:7).

**If the owner defers:** (b) stays; the item stays in progress with the test gap noted.

**What the owner provides:** a yes or no on MSAA for the main camera (cost versus visual gain); a choice between (a) and (c).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Keep the coverage-preserving mips; decide on alpha-to-coverage after the MSAA cost is measured; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Cutoffs per class are deferred; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
