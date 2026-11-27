# ISS-107: Reconcile the install counts used by the specs

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-107 (knowledge hub strategy, 2026-11-27) |
| **Severity** | minor (counts disagree; no code depends on them) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open, reported 2026-11-27; not started |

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
