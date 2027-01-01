# 0051: Displays, on-board computers and ticket printers stay out of M-0135; they are the separate proposed milestone M-0169

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-03 |
| **Decided by** | the owner, on 2026-11-22 (OPTS-052) and 2026-11-25 (M-0135 scope), recorded by the coordinating session on a read-only research report (agent `a2d8f194`) |
| **Scope** | [M-0135](../src/roadmap/phase-14/M-0135.md), [OPTS-052](../planning/issues/tasks/OPTS-052-vehicle-component-swaps.md), [M-0169](../src/roadmap/phase-18/M-0169.md) |

## Context

The priority list (item 9) asked whether displays, on-board computers and ticket printers belong in M-0135 (vehicle overrides). The question was already answered in the repo: OPTS-052 says "kept separate, milestone M-0169", and M-0135's scope note of 2026-11-25 records the same. The research report found that displays and printers change scripts and triggers, not only meshes. M-0135 covers mesh, sound, constant and script-set swaps, and M-0135 is a design gate with a checkpoint, so adding trigger wiring would widen that gate. The ticket-printer part also depends on M-0156, which is in progress.

## Decision

1. M-0135 stays design-only and unchanged. Displays, on-board computers and ticket printers are not in its scope.
2. Component swaps for those parts are the separate proposed milestone M-0169. Its ticket-printer part waits for M-0156.
3. The stale research line "Suggested milestone: M-0135, if its scope is extended" (RG-11, `docs/audit/feature-research-omsi-lotus-2026-11-22.md`) is superseded by this decision.
4. Priority item 9 is closed.

## Open

- Nothing in this decision. M-0169 is not approved to start.
