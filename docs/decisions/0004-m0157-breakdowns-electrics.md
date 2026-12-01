# 0004: Breakdowns are wanted, default off, electrics as the first failure class

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-11-30 |
| **Decided by** | owner (breakdowns wanted, default off); class chosen by the research memo, accepted by the coordinator |
| **Scope** | M-0157 |

## Context
The card asked whether breakdowns belong in OPTS and, if so, one failure class behind a setting that is off by default.

## Options (failure classes)
- Electrics (`elec_failure_general`): the stock electrics script already reads the flag, so the host only sets a variable.
- Drivetrain, engine, doors: rejected in the memo (more script contract needed, or no failure variable in the corpus).

## Decision
Breakdowns are wanted. Setting `vehicle.breakdowns` default off. First class: electrics. The failure rate (mean 150,000 m) is an OPTS assumption, labelled in code, because the OMSI option values are not in the corpus.

## Consequences
In-game check of one failure and one repair stays open. Depot repair is M-0158; HUD readout and AI vehicles are deferred.
