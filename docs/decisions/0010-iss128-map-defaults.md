# 0010: OPTS-128 uses the default answers to owner questions Q4 to Q7

| Field | Value |
| :--- | :--- |
| **Status** | decided (coordinator default); owner confirmation pending |
| **Date** | 2026-11-30 |
| **Decided by** | coordinator, default answers from the research note |
| **Scope** | OPTS-128 stages 2 and 3 |

## Context
The owner set scheduled buses only, dots with an arrow, and hover content. The research note left Q4 (heading only), Q5 (fixed-pixel dot), Q6 (existing route colour) and Q7 (how many buses on the full map) to the owner.

## Decision
Q4 to Q6 at their defaults. Q7: every scheduled bus in view, capped at 24 (`MAX_SCHEDULED`). Stage 2 (mini map) and stage 3 (full map) use these.

## Consequences
If the owner names another cap, only the constant changes. Confirmation is still to come, so this record stays pending.
