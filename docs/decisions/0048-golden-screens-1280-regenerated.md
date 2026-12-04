# 0048: The 1280x720 help and settings goldens are treated as regenerated (decision 0014); the golden test is re-run before any further change

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-03 |
| **Decided by** | the coordinating session, on a read-only research report (agent `ac020342`) |
| **Scope** | `crates/opts-game/tests/golden_screens/` (help and settings references at 1280x720) |

## Context

The priority list (item 6) said the 1280x720 help and settings goldens were stale and not recorded on the board. Decision [0014](0014-regenerate-1280-help-settings-goldens.md) records that they were regenerated in commit `ed220fba`, with 0017 and 0024 folded in. The board's gate note of 2026-12-01 still lists `screens_match_their_goldens_at_1280x720` as a known failure. Either the test still fails on master, or that run predates the regeneration. The research could not tell which, because running the test needs the machine.

## Decision

1. Item 6 is closed as done under decision 0014. No new regeneration is decided here.
2. Before any further change, run `scenes::screens_match_their_goldens_at_1280x720` without `UPDATE_GOLDEN`, through `cargo-seq.sh`.
3. If it passes, remove the stale known-failure note from the board's gate entry.
4. If it fails, review the diff images and regenerate only as decision 0014 describes. Commit only when `git status` shows the changed PNGs and nothing else.

## Open

- The test result is unknown until it is run on the machine.
