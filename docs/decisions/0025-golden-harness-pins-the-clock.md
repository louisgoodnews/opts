# 0025: The golden harness pins the clock; plan goldens are not regenerated for the clock

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the golden agent's review |
| **Scope** | `crates/opts-game/tests/golden_screens/`; the plan-1, plan-2 and plan-4 goldens |

## Context
Four plan goldens (plan-1-where at 1280x720 and 1920x1080, plan-2-what and plan-4-review at 1280x720; dark and light) show the footer clock. The rendered clock is the wall clock, so the golden fails with the time of day (21:30 and 21:57 against 13:39 or 21:30). Only the clock digits differ; the label fix (decision 0018) does not touch them.

## Options
a. Regenerate the plan goldens at the current time. Rejected: they would pass once and fail again at another time.
b. Pin the clock in the golden harness to a fixed time, so every golden renders the same clock. Chosen.
c. Remove the clock from those screens. Rejected: changes the screen the player sees.

## Decision
Option b. The harness sets a fixed clock for golden renders. The plan goldens are then compared as they are; they are regenerated only if their content, other than the clock, changed.

## Consequences
The plan goldens are not in the decision 0024 set. The harness change is test-only.
