---
id: OPTS-292
type: task
title: "Reference-view sweep for the scripted A/B run (6 to 8 views, three maps)"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0057
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-292: Reference-view sweep for the scripted A/B run (6 to 8 views, three maps)
## Description

Reference-view sweep for the scripted A/B run (M-0057): 6 to 8 views on three maps. The minimal harness exists (`scripts/visual-ab.sh`). The results are kept outside the repository.

## Done when

- [ ] 6 to 8 reference views are captured on the three maps with the harness.
- [ ] The place where the results are kept is recorded in the issue.

## Decision brief (2026-12-31)

**Question 1.** Which three maps and which 6 to 8 views make up the reference sweep?
- **Recommendation:** pick three maps with different character (one river/shore map, one city map, one rural map) so the water and lighting items (OPTS-290, OPTS-294) are covered. Two candidates are named in the repository: `Lemmental_Neuenbreid` (water and shore examples; `docs/src/formats/map/tiles.md:205`) and `HafenCityHamburg` (used as a water-texture example; `tiles.md:207`). The third is the owner's choice. **Unverified:** the pose list inside `scripts/visual-ab.sh` was only read from its header (lines 1-12).

**Question 2.** Where are the results kept?
- *(a) Outside the repository, in the scratch folder, path recorded in the issue.* Benefit: OMSI-derived pictures stay out of the repo (CLAUDE.md §8). Cost: not versioned. Risk: lost if the scratch folder is cleaned.
- *(b) In `docs/`.* Cost: pictures of OMSI content in the repository. Risk: ADR-0002 conflict. **Not recommended.**
- **Recommendation: (a).** The ticket already requires the path to be recorded.

**If the owner defers:** the A/B run for M-0057 stays unrun; the water and light decisions (OPTS-290, OPTS-294) have no shared reference views.

**Support.** The script takes the map folder name, the vehicle and an output folder through the `OUT` variable (header, lines 1-12). It needs OMSI and `OPTS_BIN`; the agent cannot run it here (no OMSI installation checked).

**What the owner provides:** the three map names; a machine with OMSI and a GPU; the scratch location to record.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: `Lemmental_Neuenbreid`, `HafenCityHamburg` and Berlin-Spandau. The views come from the pose list of `visual-ab.sh`; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
- **Q2.** Decision 2027-01-02: Outside the repository; the path goes into the ticket; see [0099](../../../decisions/0099-owner-decisions-2027-01-02-game-vehicles-and-content.md).
