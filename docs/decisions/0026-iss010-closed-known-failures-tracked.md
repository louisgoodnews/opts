# 0026: OPTS-010 is closed; the two known gate failures stay on their own items

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the OPTS-010 agent's report |
| **Scope** | OPTS-010 (dependency advisories, font licence texts) |

## Context
OPTS-010 asked for `cargo deny check advisories` to pass and for the font licence notices to be confirmed. On `agent/iss010-deny` the advisories pass with seven documented unmaintained exceptions, the full licence texts are in the binary and in Help → About (decision 0008), and `rusqlite` is migrated. The full gate shows three failures: the known 1280x720 golden, the lane-change test, and a frame-time test that passes alone and fails only under load.

## Options
1. Keep OPTS-010 open until every gate test is green. Rejected: the two known failures are tracked on their own items, and OPTS-010's own acceptance is met.
2. Close OPTS-010 now and track the three failures on their own items. Chosen.

## Decision
Option 2. OPTS-010 is marked done on the board with the commit hash of the licence and advisory changes. The 1280x720 golden is tracked under decision 0014 and its follow-up; the lane-change test is tracked under decision 0007; the frame-time test is tracked as a load-sensitive timing test (decision 0016).

## Consequences
A gate that shows only these tracked failures is accepted for merging.
