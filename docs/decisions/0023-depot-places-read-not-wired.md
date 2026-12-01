# 0023: Depot places are read from [depot] objects but do not drive wash or tanking yet

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the corpus check (decision 0013 Notes) |
| **Scope** | M-0158 depot wash and tanking; the depot place path |

## Context
Decision 0013 chose the `[depot]` flag as the depot source. The corpus check found 71 files carrying the flag. A sample of ten placed objects gave 5 depot-like (wash halls, depot buildings), 3 not depots (a placeholder, a crossing), and 2 unclear. The flag alone is not a clean signal.

## Options
1. Wire depot places into the wash and tank now. Would wash and tank at a placeholder or a crossing.
2. Read the places and keep them unwired until a filter is decided. Chosen.
3. Drop the flag and find another source. Rejected: no other source in the formats (decision 0013).

## Decision
Option 2. The depot place is read and tested, but the wash and tank do not use it in play. Before wiring, one of these is needed: a name or model filter that excludes placeholders and crossings, or an in-game check at a real depot.

## Consequences
M-0158's depot wiring and its in-game acceptance stay open. Whether OMSI lets a bus wash or tank at such an object is also unverified.
