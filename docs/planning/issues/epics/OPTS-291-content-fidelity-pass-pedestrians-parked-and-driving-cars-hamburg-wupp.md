---
id: OPTS-291
type: epic
title: "Content fidelity pass: pedestrians, parked and driving cars, Hamburg, Wuppertal stations and T-crossings"
status: in-progress
resolution: null
priority: critical
severity: null
milestone: M-0090
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-291: Content fidelity pass: pedestrians, parked and driving cars, Hamburg, Wuppertal stations and T-crossings
## Description

Items R-34 to R-42 of the content fidelity pass (M-0090). In progress since 2026-10-18 on `agent/content-fidelity`:

- R-34, R-35, R-37, R-38, R-39 and R-41 are fixed or re-checked without a defect (registry MI-0059 to MI-0062, awaiting the project lead);
- R-36 is partly done: the tile streaming item is complete, the cold model load (Q-SP01) is open;
- R-42 is not reproduced: it needs a map position from the project lead (MI-0063).

## Done when

- [ ] Each of R-34 to R-42 is fixed, or re-checked without a defect, with its registry entry updated.
- [ ] R-42 is reproduced from the map position the project lead gives.
- [ ] The cold model load (Q-SP01) is decided.

## Decision brief (2026-12-31)

**Question 1: What happens to R-42 (Wuppertal T-crossings turned by 90°)?** It is not reproduced. Registry entry MI-0063 (`docs/src/quality/mesh-issue-registry.md:89`) says it needs a junction (map, tile, junction) from the project lead. The same entry reports that on `Wuppertal2` the mirrored sense meets spline ends more often (110 against 14 of about 400 outer ends), but the four quarter turns give equal counts within noise, so the counts alone cannot decide.
- A. The project lead gives one junction; the team reproduces and fixes it. Benefit: a real test case. Cost: owner time. Risk: none.
- B. Close R-42 as not reproduced, with MI-0063 as the record. Benefit: the item closes. Cost: a possible visible defect stays. Risk: medium.
- C. Keep it open with no deadline. Benefit: none. Cost: OPTS-291 stays `in-progress`, at critical priority.

*Recommendation: A; if no junction arrives, B.* *If deferred:* R-42 stays open; Done-when 2 cannot be met.

**Question 2: Does the project lead accept the re-checks for R-34 to R-41?** Registry entries MI-0059 to MI-0062 (`docs/src/quality/mesh-issue-registry.md:85-88`) record them as fixed or re-checked, "awaiting the project lead".
- A. Accept each entry. Benefit: closes Done-when 1. Cost: a review. Risk: low.
- B. Reopen specific entries. Cost: more work. Risk: low.

*Recommendation: A,* after the owner reads each entry's trace. *If deferred:* Done-when 1 stays open.

**Question 3: How is the cold model load (Q-SP01) decided?** Description says the cold load is open. The plan `docs/dev/plans/r36-cold-load-plan-2026-12-22.md` (section 4, about lines 118 to 134) gives four choices:
- A. Accept the current cold load. Benefit: no code. Cost: slow loading screen; the plan says Köln is at about 4 s against a below-4 s target. Risk: low for driving.
- B. Extend the existing chain cache. Benefit: cheap if the parse dominates. Cost: depends on the measurement. Risk: low.
- C. A new persisted format for built parts. Benefit: largest gain. Cost: high; stale-part risk. Risk: high. The plan calls it the owner's call.
- D. Worker threads for texture and model preparation (`docs/src/architecture/streaming-performance.md`, near line 152). Benefit: helps loading. Cost: shared-cache work. Risk: medium. It does not target driving stalls.

*Recommendation: measure first (the plan's step 1 names the test), then A if Köln meets the target, else B. Do not choose C now.* *If deferred:* R-36 stays partly done.

**Evidence read:** `OPTS-291` Description and Done-when; registry rows MI-0059 to MI-0063; the cold-load plan section 4 (by line range). Not verified: the registry rows' traces in full.

**Owner needs:** a junction from the map (Q1), registry acceptance (Q2), and the cold-load target decision (Q3; the plan asks whether the Köln figures become pass or fail rules).

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Open on 2027-01-02, not decided. Recommendation: Name one junction; otherwise option B of the brief; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Open on 2027-01-02, not decided. Recommendation: Accept each entry after reading its trace; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q3.** Decision 2027-01-02: Measure first; keep option A if Köln meets the target, otherwise B; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
