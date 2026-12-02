# 0034: The depot filter matches [groups] on the top category only

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the depot-filter worker's reading |
| **Scope** | decision 0031; the crossing rule over `[groups]` |

## Context
Decision 0031 drops crossing objects whose `[groups]` matches `kreuz` or `crossing`. Matching any group gives 51 kept; matching the top category only gives 52 kept. The difference is Spryndorf Betriebshof, a real depot filed under a sub-group named Crossings.

## Decision
Match `[groups]` on the top category only. Spryndorf Betriebshof is kept.

## Consequences
A crossing filed under a top category without those words is kept (false positive, as in 0031).
