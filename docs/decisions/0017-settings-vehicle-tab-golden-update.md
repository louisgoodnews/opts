# 0017: The settings Vehicle tab is intended; its golden is updated

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-01 |
| **Decided by** | coordinator, on the research finding |
| **Scope** | settings-interface 1280x720 golden; commit 2f958083 (M-0141) |

## Context
The 1280x720 settings-interface golden (committed 8429d056) predates the Vehicle category added in 2f958083. The category is recorded in BOARD and in M-0141 as requested by the project lead (vehicle.setup, vehicle.fuel, vehicle.start_lights).

## Decision
The tab is intended. The golden is regenerated once the change in decision 0018 has landed, so that the golden is taken on the final rendering.

## Consequences
The Content and Advanced tabs move down in the reference, as the tab list now has six entries.
