# 0016: A slice waits for green timing tests; they are rerun at low load before any commit

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator |
| **Scope** | M-0161 and every slice whose gate shows a timing failure |

## Context
Two timing assertions outside the changed code failed under machine load near 700: `capture_record` (burst interval) and the settings content page (build within a frame). Neither is on the known pre-existing list. The M-0161 slice cannot be judged while the load is that high.

## Options
1. Commit now and record the timing failures as unrelated. Rejected: a commit on a red gate hides a real flaky or slow path.
2. Rerun only the rail test and the two timing tests at low load, then commit if they pass. Chosen.
3. Wait for a full green gate at any load. Rejected: the load may stay high for hours.

## Decision
Option 2. A timing failure that does not reproduce at low load is recorded with its load figure. One that reproduces at low load is a defect and is fixed before the slice lands.

## Consequences
Slices can wait for a quiet machine. The load figure is written into the commit body or the board entry.
