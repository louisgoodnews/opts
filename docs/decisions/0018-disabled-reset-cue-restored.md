# 0018: The disabled Reset cue is restored; the contrast fix stays

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research finding |
| **Scope** | disabled text buttons (`opts-gui` components/button); Reset rows in settings; commit d3fd638e (OPTS-056) |

## Context
d3fd638e raised disabled text-button labels to 4.5:1 contrast by drawing them in OnSurfaceVariant without the disabled scrim. The logic is unchanged (Reset is disabled at its default), but on default rows the Reset buttons now look enabled. The commit's own test checks only that the two colours differ, so it did not catch this.

## Options
1. Update the golden to the new look. Rejected: it hides a lost disabled cue.
2. Revert the contrast fix. Rejected: it fixed a real accessibility finding (OPTS-056).
3. Keep the contrast fix, and give disabled text buttons a lower-emphasis role that stays at or above the text minimum, or restore the scrim for Reset rows. Chosen.

## Decision
Option 3. Add a test that a disabled Reset is visibly different from an enabled one by a measured contrast step, not only by a colour inequality. Then regenerate the goldens (decision 0014 and 0017).

## Consequences
The golden regeneration waits for this fix, because the rendering changes.
