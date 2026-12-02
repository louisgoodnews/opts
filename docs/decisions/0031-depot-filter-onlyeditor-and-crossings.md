# 0031: The depot-place filter drops editor-only dummies and crossing objects

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | coordinator, on the research recommendation (option A) |
| **Scope** | depot places from `[depot]` objects (decisions 0013, 0023); `crates/opts-world-load/src/tile/object.rs` |

## Context
Decision 0023 keeps the depot wash unwired until the `[depot]` flag is filtered. The corpus check found 71 flagged files; the sample had placeholders and crossings among the depot-like objects.

## Options
A. Drop objects whose `.sco` has `[onlyeditor]` (11 placements, all dummies), and drop objects whose `.sco` has `[path]` and whose path or `[groups]` matches `kreuz` or `crossing` (8 placements). The corpus result: 52 kept, 19 dropped. Chosen.
B. Use `[path]` alone. Rejected: it would drop Spandau Bus Depot, a real depot.
C. Use `[script] Betriebshof.osc`. Rejected: only two files, too narrow.
D. Use proximity to tile splines. Rejected: cannot separate depots from crossings.

## Decision
Option A. The filter is applied where the depot marker is spawned. Tests: an `[onlyeditor]` depot is not a place; a crossing depot is not a place; a plain `[depot]` mesh is. A corpus test is skipped when OMSI is absent.

## Consequences
The name rule is a heuristic: a crossing without those words in its path or group would be kept (false positive). Wiring the wash and tanking into play remains a separate step after an in-game check at a real depot (decision 0023).
