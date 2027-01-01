# 0052: Stale issue status lines are corrected to master; ADR-0016's diagram is redrawn to match the code (binary does not depend on the reader)

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-03 |
| **Decided by** | the coordinating session, on a read-only research report (agent `a7a5ee10`), verified against `git merge-base --is-ancestor`, `crates/opts-omsi-binary/Cargo.toml` and `crates/opts-omsi-reader/Cargo.toml` |
| **Scope** | [OPTS-125](../planning/issues/bugs/OPTS-125-script-text-install-root-guard.md), [OPTS-108](../planning/issues/tasks/OPTS-108-knowledge-hub-validation-check.md), [OPTS-109](../planning/issues/epics/OPTS-109-epic-omsi-reader-foundation.md), [ADR-0016](../src/adr/0016-omsi-reader-foundation.md) |

## Context

Priority item 10 asked for three confirmations. Two were stale wording, and one exposed a conflict inside ADR-0016.

## Decision

1. **OPTS-125:** the fix commits (`f7646d92`, `fc02f7c3`) are on master. The "both in `integration`" wording is corrected to "on master". Status is unchanged: fixed.
2. **OPTS-108:** commit `8c606a58` is on master. "now in `integration`" is corrected to "now on master". Status is unchanged: in progress, because the Done-when checks are open.
3. **OPTS-109 and ADR-0016:** the binary branch does not depend on the reader. `opts-omsi-binary`'s only OPTS dependency is `opts-omsi-text`, and `opts-omsi-reader` has no OPTS or Bevy dependency. ADR-0016's text agrees with this, but its diagram draws the binary branch under the base. The diagram is redrawn to show the binary branch as separate. OPTS-109's Done-when item that expects `opts-omsi-binary` to depend on `opts-omsi-reader` is withdrawn, because it contradicts the decided design.

## Open

- OPTS-109 stays open for its other Done-when items.
- OPTS-108 stays in progress for its open checks.
