---
id: ISS-107
type: task
title: "Reconcile the install counts used by the specs"
status: in-progress
resolution: null
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [bf4383b3]
labels: []
created: 2026-11-27
updated: 2026-12-25
---

# ISS-107: Reconcile the install counts used by the specs

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-107 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (counts disagree; no code depends on them) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | in progress: resolved in part 2026-11-29 (`bf4383b3`); 8 earlier values explained, 18 unexplained (❓) |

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
- [~] Every count for the listed extensions in the specs names a dated source: done for the specs touched; `sco-sli-audit.md` (`.sli` 13,363 / 12,382), `overview.md` and the glossary `omsi-files.md` were not re-edited.
- [ ] Report 02 mismatch 9 is closed in a new report: not done; report 02 still states the old values.
