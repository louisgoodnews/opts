---
id: OPTS-107
type: task
title: "Reconcile the install counts used by the specs"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [bf4383b3, 08f8f068]
labels: []
created: 2026-11-27
updated: 2027-01-02
---

# OPTS-107: Reconcile the install counts used by the specs

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-107 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (counts disagree; no code depends on them) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | done: counts dated and mismatch 9 closed in report 09 (`08f8f068`) |

## Problem

The same extension has different counts depending on the source. The census in `docs/knowledge/reports/01-installation-inventory.md` is dated 2026-11-27. The inventory in `docs/src/formats/inventory.md` is dated 2026-10-04. The spec pages mix the two. Report 02 (mismatch 9) reports these differences:

- `.surf`: 1,182 in the inventory, 1,280 in `misc-types.md`, 1,631 in the census.
- `.rpc`: 77 in the inventory, 142 in `misc-types.md`, 143 in the census.
- `.rdy`: 5,590 in the inventory, 8,198 in the census.
- `.prt`: 13,344 in the inventory, 16,071 in the census.
- `.o3d`: 165,766 in scope in the inventory, 174,722 in the census (01 explains part of this by the inventory's skipped-folder rule).

Report 01 also disagrees with itself: `.bus` is 1,492 in its content table (from `find -name '*.bus'`) and 1,497 in its census (by extension). `.map` is 18,307 and 18,309. The likely cause is that `find -name` is case-sensitive and the census key is lower-cased, so a few files with upper-case extensions are counted in only one of them. That has to be checked, not assumed.

## Goal

Every count in the hub and the specs names its scan date and comes from one reference census. The two known differences inside report 01 are explained.

## Next

1. Mark `docs/src/formats/inventory.md` as superseded by the 2026-11-27 census, in its header only.
2. Check the `.bus` and `.map` differences with a case-sensitive and a case-insensitive search. Record the commands and the result.
3. Replace counts in `misc-types.md`, the overview and the report 02 matrix with census values, each with its date. Where the spec's count is a count of references rather than files, say so.
4. For `.surf` and `.rpc`, check both sources and record which one is right for the install date.

## Done when

- `inventory.md` header states its date and that it is superseded.
- The `.bus` and `.map` differences are explained in writing, with both commands.
- Every count for the listed extensions in the specs names a dated source.
- Report 02 mismatch 9 is closed in a new report.

## Resolution (2026-11-29)

Re-run with `python3 scripts/install_counts.py --install "<OMSI_ROOT>" --date 2026-11-29` (default suffix list plus the extra suffixes listed in report 01). Every count is in the table of [report 01, Re-count](../../../knowledge/reports/01-installation-inventory.md#re-count-2026-11-29-iss-105-iss-107) with its definition and split.

- Step 1: `inventory.md` header now states that its counts are superseded (2026-10-04 scan) by report 01.
- Step 2: `.bus` 1,497 whole install, 1,492 is `Vehicles/` only (explained). `.map` 18,309 whole install, 18,307 under `maps/` (explained). Both checked with case-sensitive and case-insensitive counts: `.bus` has no upper-case names, `.map` none either.
- Step 3: specs updated with dated re-counts: `misc-types.md` (`.hum`, `.cti`, `.otp`, `.zug`, `.rdy`, `.rra`/`.surf`, `.rpc`), `tiles.md` (`.terrain`, `.prt`, `.o3d.hole`, `.surf`, tile `.map`), `wav.md`, `sli.md`, `dat.md`, `off.md`.
- Step 4: the explained values are: `.bus` 1,492, `.map` 18,307, `.dat` 1, `.off` 5, `.oft` 1,061, `.rpc` 77 and 142, `.sli` 15,825. The unexplained (kept as ❓) are: `.osc` 5,821, `.wav` 42,375, `.rdy` 5,590, `.prt` 13,341 and 13,344, `.terrain` 12,273, `.hole` 147, `.zug` 245 and 208, `.org` 385, `.cti` 3,152, `.hum` 58, `.otp` 59 and 56, `.sli` 12,382, `.surf` 1,182 and 1,280, plus `.bus` 1,485 (02).
- The `.dds` census key differs by one from the script (117,462 against 117,461); not in this issue's list, not chased.

Done-when:
- [x] `inventory.md` header states its date and that it is superseded.
- [x] The `.bus` and `.map` differences are explained in writing, with the commands.
- [x] Every count for the listed extensions in the specs names a dated source, in the line or in the page header (`08f8f068`).
- [x] Report 02 mismatch 9 is closed in a new report ([report 09](../../../knowledge/reports/09-install-count-reconciliation.md), `08f8f068`); report 02 is frozen.

## Decision brief (2026-12-31)

Prepared by the decision-prep pass (group 04). Nothing here is decided. Evidence was read in this pass unless marked "unverified". Related: OPTS-105, OPTS-108.

Open questions: 3.

### Q1. Keep the unexplained counts as "❓", or spend time on them?

The Resolution lists 18 values that the 2026-11-29 re-count does not explain: `.osc` 5,821; `.wav` 42,375; `.rdy` 5,590; `.prt` 13,341 and 13,344; `.terrain` 12,273; `.hole` 147; `.zug` 245 and 208; `.org` 385; `.cti` 3,152; `.hum` 58; `.otp` 59 and 56; `.sli` 12,382; `.surf` 1,182 and 1,280; `.bus` 1,485.

- **(a) Keep them as "❓" with the date and the scan command.** Benefit: honest, cheap. Cost: specs show two numbers for some extensions. Risk: low; no code depends on them (ticket Severity line).
- **(b) Run a per-extension diff against the census for each of the 18 values.** Benefit: most may be scope or date differences. Cost: agent work per batch plus an install run. Risk: low.
- **(c) Pick one source for all and delete the rest.** Benefit: one number everywhere. Cost: loses the history. Risk: hides a real difference.

- **Evidence:** ticket Resolution, Step 4 list (read). `docs/src/formats/inventory.md` header is superseded (ticket Step 1). The census is `scripts/install_counts.py` (ticket Resolution).
- **Recommendation: (a) now, (b) only for `.rdy` and `.surf`**, because OPTS-110 depends on the `.rdy` count (OPTS-110 gives 8,198 files against the inventory's 5,590). **If deferred:** the "❓" labels stay; no reader or test changes.
- **Owner needs to provide:** nothing for (a). For (b), a run of the scan on the owner's install if the agent's path is not available.

### Q2. For `.surf` and `.rpc`, which source is right for the install date?

Step 4 of the ticket says to check both sources. `.rpc` is explained (77 inventory, 142 `misc-types.md`, 143 census; the Resolution gives 77 and 142 as explained). `.surf` is still 1,182 against 1,280 and is on the unexplained list.

- **(a) Accept the census (2026-11-27) as the reference for both, mark the difference "❓".** Benefit: one rule. Cost: `.surf` stays uncertain.
- **(b) Check the `.surf` definition in `misc-types.md` (count of references or of files).** Benefit: may explain the gap. Cost: small. Risk: none.
- **Recommendation: (b), then (a).** **If deferred:** the census value stays the reference, as now.
- **Owner needs to provide:** nothing.

### Q3. Close report 02, mismatch 9, in a new report?

- **(a) Write the new report closing mismatch 9 (agent work).** Benefit: Done-when item met.
- **(b) Close it by a note in report 02 and drop the new-report requirement.** Benefit: no new file.
- **Recommendation: (a).** **If deferred:** the ticket stays `in-progress`, and report 02 keeps the old values (as the ticket says now).
- **Owner needs to provide:** nothing.

### Decision order for this ticket
Q1. It sets the rule the other count tickets follow.

## Decisions of 2027-01-02

Taken by the decision agent under the owner's advance authorisation.

- **Q1.** Decision 2027-01-02: Unexplained counts stay ❓ with date and command; only `.rdy` and `.surf` are pursued; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q2.** Decision 2027-01-02: Check the `.surf` definition first; until then the census value counts; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).
- **Q3.** Decision 2027-01-02: An agent writes the report that closes mismatch 9; see [0095](../../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md).

## Swarm b05 (2027-01-02)

2027-01-02 swarm b05: done. `.surf` check (decision 0095 Q2): every figure counts files; 1,280 is 1,182 plus the 98 files in the folders the inventory skips, and 142 `.rpc` is 77 plus 65 ([report 09](../../../knowledge/reports/09-install-count-reconciliation.md)). The later census values stay the reference and the remaining differences stay ❓ (Q1). Dates were added to `repaints.md`, `x.md`, `o3d.md`, `sco-sli-audit.md` and `misc-types.md` (`08f8f068`). No install was read.
