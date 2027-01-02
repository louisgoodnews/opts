# 09: Install count reconciliation (report 02, mismatch 9)

| Metadata | Value |
| :--- | :--- |
| **Report** | Closes [report 02](02-format-coverage.md), mismatch 9 |
| **Date** | 2027-01-02 |
| **Ticket** | [OPTS-107](../../planning/issues/tasks/OPTS-107-inventory-count-reconciliation.md) |
| **Status** | Read from committed documents; no install was read for this report |

Report 02 is not edited. This report supersedes its mismatch 9 only.

## Mismatch 9: closed

Report 02 found `.surf` at 1,182 in [inventory](../../src/formats/inventory.md) and 1,280 in
[misc types](../../src/formats/text/misc-types.md), and `.rpc` at 77 and 142. Both come from the scan of 2026-10-04.

**Definition.** All four figures count files, not references.

**Explanation.** The inventory leaves out folders that hold `.exe` or `.dll` files and lists what they held
([skipped folders](../../src/formats/inventory.md#skipped-folders)): 98 `.surf` and 65 `.rpc` files.

| Extension | Inventory (in scope) | Skipped folders | Sum | `misc-types.md` |
| :--- | ---: | ---: | ---: | ---: |
| `.surf` | 1,182 | 98 | **1,280** | 1,280 |
| `.rpc` | 77 | 65 | **142** | 142 |

So neither page was stale on 2026-10-04: one counted the tree without the skipped folders, one the whole tree.

## Current figures

The reference census is [report 01](01-installation-inventory.md) (2026-11-27, re-count 2026-11-29):
`.surf` 1,631 and `.rpc` 143. The rise from 1,280 and 142 to these figures is not explained ❓
(different scan dates; no per-file comparison exists).

## Not explained

`.rdy` 5,590 against 8,198, `.prt` 13,344 against 16,071 and `.o3d` 165,766 against 174,722 stay ❓
(decision [0095](../../decisions/0095-owner-decisions-2027-01-02-formats-and-evidence.md), OPTS-107 Q1).
The skipped-folder rule is a candidate for `.o3d`; it was not checked, because the inventory lists only the top
extensions of the skipped folders.
