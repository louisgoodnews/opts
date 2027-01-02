---
id: OPTS-303
type: task
title: "F-MESH-MISSING (343): .o3d absent from the installation; optional repair by name"
status: backlog
resolution: null
priority: high
severity: null
milestone: M-0054
epic: null
blocked_by: []
relates_to: []
commits: []
labels: []
created: 2026-12-31
updated: 2027-01-02
---

# OPTS-303: F-MESH-MISSING (343): .o3d absent from the installation; optional repair by name
## Description

Decision task for M-0054. 343 findings: `.o3d` files are absent from the installation. That is a data defect. An optional repair by name is open. The card names no owner: it is an open question.

## Done when

- [ ] The owner decides whether the optional repair by name is done.
- [ ] The decision is recorded in the issue; if the repair is chosen, the repaired objects are checked.

## Decision brief (2026-12-31)

**Question 1 (the owner decision named in the ticket). Should the loader repair a missing `.o3d` mesh by file name, as it already does for textures?**

**Facts.** 343 `F-MESH-MISSING` findings. Of these, 337 are unreferenced objects whose `.o3d` is not in the installation; for 124 of them the same file name exists elsewhere in the installation. They are data defects of the installed packs, not loader bugs (`docs/src/meta/scenery-benchmark-triage-2026-10-12.md:62`). Only a handful are referenced, so only those can render differently. The triage itself says: "OMSI itself would not; recorded, not decided" (`scenery-benchmark-triage-2026-10-12.md:84`).

**Options**
1. *No repair (OMSI parity).* Benefit: the loader matches the game; no guessing. Cost: 124 same-named files stay unused. Risk: none known.
2. *Repair by name, behind an off-by-default option, logged per file.* Benefit: the user can opt in; visible choice. Cost: code and a test; a wrong match may show the wrong object. Risk: medium (a same-named file may be a different object).
3. *Repair by name by default.* Benefit: most objects render. Cost: silent substitutions. Risk: high.

**Recommendation: option 1**; if the owner wants more visible objects, option 2 with logging. Option 3 is not recommended.

**If the owner defers:** the loader keeps reporting the 343 as diagnostics; nothing renders differently.

**What the owner provides:** the decision (1, 2 or 3), recorded in the issue; if option 2 is chosen, a sample of five same-named matches checked by a person with OMSI, to confirm they are the intended objects.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: No repair by name; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
