# 0027: OPTS-002 is closed after the browser drive-by passed on the logger fix

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the rerun result (decision 0022) |
| **Scope** | OPTS-002 (control-server browser drive-by); the control-server item on the board |

## Context
The first drive-by failed because the level string was not applied (decision 0022). The logger fix (`e3c38a04`) makes the level take effect, and the rerun passed: three DEBUG refusals from `opts_bevy::control`, the raw HTTP line got -32700 and not a page, and the authenticated ping answered.

## Decision
OPTS-002 is closed. The control-server item on the board is done with the fix and the record commit (`e3c38a04`, `2835e9be`).

## Consequences
The rerun is the acceptance evidence; it is recorded in the OPTS-002 issue file with its run folder.
