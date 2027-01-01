# 0033: A bus stop is a station id that a placed [busstop] object carries (Q-T08)

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the research recommendation (option C) |
| **Scope** | M-0099 (bus-stop definition); Q-T08; OPTS-053 and M-0170 (stop-dependent fares) |

## Context
Q-T08 asks how a timetable's `<ID code>` resolves to a stop. Three candidates: a placed `[busstop]` object (18,880 unique codes over 47 maps); a station id in `Busstops.cfg` (5,506 entries, 4,599 used by trips); or both. The card's figure of 4,617 of 6,287 did not reproduce; map-wide the match is 100 % where the card counted per folder.

## Options
A. The placed `[busstop]` object only. Chosen for the physical position and the passenger spot only.
B. The `Busstops.cfg` station id only. No position.
C. A station id from `Busstops.cfg` that a placed `[busstop]` object carries. 4,426 of 4,599 trip stations (96 %) match. Chosen as the definition.

## Decision
Option C. Fares and boarding key on the station id (unique per map). The placed object gives the position. The card's Q-T08 figure is corrected to the reproduced count.

## Consequences
A station with no placed marker has no position, so no in-world trip or fare can happen there; 173 trip stations are in that set. The rule is unverified in game until a dated run confirms how OMSI resolves the id.
