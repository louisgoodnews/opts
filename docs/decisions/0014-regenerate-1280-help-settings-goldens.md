# 0014: Regenerate the 1280x720 help and settings goldens

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research recommendation (regenerate after reviewing the diffs) |
| **Scope** | `crates/opts-game/tests/golden/` (help and settings-interface at 1280x720, dark and light) |

## Context
`scenes::screens_match_their_goldens_at_1280x720` fails on four references: help-1280x720-dark and -light (64,900 pixels differ), settings-interface-1280x720-dark and -light (2,600 pixels). The help changes are intended: the Credits tab (OPTS-082), the chip-width fix (M-0174, M-0164), the F10 label. The settings change is the two passenger rows added by M-0124 (0be322cb), which the interface reference was not regenerated for. The other 1280x720 scenes pass.

## Options
1. Regenerate the four references after reviewing the diff images. Chosen.
2. Fix the screens to match the old references. Rejected: the changes are intended.
3. Remove the 1280 test. Rejected: hides a real gate.

## Decision
Option 1. Run `UPDATE_GOLDEN=1 cargo test -p opts-game --test golden_screens` through the lock wrapper. Commit only if `git status` shows the four PNGs and nothing else changed. Any other changed file means the renderer changed and must be investigated first. Review the diff images before committing.

## Consequences
The commit cites the source commits (81bb738c's neighbours, 0be322cb).

## Notes
- 2026-12-01: done in commit `ed220fba` (eight goldens: help and settings-interface at 1280x720, and settings-graphics at 1280x720 and 1920x1080, dark and light). The scope grew by the decisions in 0017, 0018, 0024 and 0025; the plan goldens were not regenerated (their only change was the footer clock, pinned in `ed7b4e74`, decision 0025). Golden tests: 6 passed, 0 failed.
- Open: a visual check of the disabled Reset labels on the dark theme (decision 0018).
