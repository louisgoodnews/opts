# 0024: The disabled text-label fix may update every golden it changes, once each diff is shown to be only that change

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the golden agent's findings |
| **Scope** | decision 0018 (disabled Reset cue); goldens under `crates/opts-game/tests/golden/` |

## Context
The fix for decision 0018 changes the colour of every disabled text-button label. Sixteen goldens beyond the four in decision 0014 also changed: plan and settings-graphics screens, at 1280x720 and 1920x1080. Those screens have text-button Reset rows or disabled labels.

## Options
a. Accept all 16 without looking. Rejected.
b. Revert the 16 and commit only the four plus the source fix. Rejected: the other golden tests would then fail.
c. Review each changed image: accept a file only if every changed pixel is a disabled-label colour change. Revert any file that shows anything else. Chosen.

## Decision
Option c. The review is recorded in the commit body: which files were accepted, and that each one differs only in disabled text-label pixels.

## Consequences
If a file shows any other change, it is reverted and that screen becomes its own investigation.
