# 0015: Holidays are not applied to the timetable day rule yet

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research recommendation (option B) |
| **Scope** | M-0155; `tour_runs_on` and `line_runs_on`; `opts-holidays` |

## Context
`opts-holidays` can already say a day is a public holiday (`Holidays::day_kind`). The M-0155 day rule ignores holidays. OMSI's own rule for holidays is not in the docs. The Berlin-Spandau holiday file ends in 2015, so a holiday rule changes nothing on that map today.

## Options
A. Apply holidays now, through one shared function that the timetable and the player's trip list both use.
B. Defer, keep the rule, record the open question. Chosen.
C. Apply to the player's trip list only. Rejected: both lists already share `tour_runs_on`.

## Decision
Option B. Fix the docs now: the timetable and scheduled-traffic pages say holidays are not applied. Add the open question "does OMSI run Mo-Fr tours on a public holiday, or only Sunday tours?" to the timetable doc.

## Consequences
A holiday run appears on the day until the rule is known. Option A is a small change to make once OMSI's behaviour is confirmed, with a test.

## Notes
- docs updated 2026-12-01 in commit d8340047 (timetable and scheduled-traffic pages, Q-TT-09, M-0050 line).
