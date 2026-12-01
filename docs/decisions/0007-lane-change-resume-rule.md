# 0007: A lane change has a resume rule for slow changers; the spec criteria are kept

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | owner (chose "change the acceleration design"); design chosen by the agent and accepted |
| **Scope** | M-0111 criterion 4; `opts-traffic` lane-change test |

## Context
`one_hundred_seeded_lane_changes_meet_the_gentleness_criteria` had never passed. A changer at about 3 m/s needs about 8.0 s to reach 90 % of its desired speed with the IDM max acceleration of 1.4 m/s2; criterion 4 allows 8 s.

## Options
1. Raise the speed floor (MIN_SPEED) to 4 or 5 m/s: recovery passes, but the change rate falls to 73 % or 68 % (criterion needs 95 %). Rejected.
2. Raise the global max acceleration. Rejected: changes all traffic.
3. A resume rule: for 8 s after a change, a changer below 90 % of its desired speed may accelerate at up to 1.6 m/s2. Chosen.
4. Relax criterion 4. Not taken: the spec stays as written.

## Decision
Option 3, commit ad92f3f6, merged as 4419eaa4. The test is unchanged and passes; the change rate stays above 95 %.

## Consequences
Slow changers accelerate harder for 8 s. The rule needs a game check that it does not look abrupt; that check is open.
