---
id: OPTS-131
type: bug
title: "A failed catalogue open leaves the session without a catalogue and without discovery"
status: done
resolution: completed
priority: low
severity: minor
milestone: null
epic: null
blocked_by: []
relates_to: []
commits: [071f5428]
labels: []
created: 2026-12-02
updated: 2026-12-25
---

# OPTS-131: A failed catalogue open leaves the session without a catalogue and without discovery

| Field | Value |
| :--- | :--- |
| **Issue** | OPTS-131 (first-run log review, 2026-12-02) |
| **Severity** | minor (the game runs; menus and the driver lookup lose the catalogue for the session) |
| **Milestone** | none fits; closest phase 9 ([M-0088](../../../src/roadmap/phase-9/M-0088.md)), see [decision 0044](../../../decisions/0044-catalogue-open-retry-notice.md) |
| **Status** | done: locked catalogue open is retried and reported (`071f5428`); a timed re-open is left to the owner |

## Problem

`start_catalogue_service` opens the catalogue once at startup. If the open fails (for example `database is locked` after the 5 s busy wait, decision 0040 (on branch `agent/first-run-errors`, not yet on master)), it logs an error and returns. The `CatalogueService` resource is never inserted, so:

- no discovery starts, even when the catalogue is stale;
- the menus stay empty until the next launch;
- the player sees no notice (only the error log line).

The driver profile now falls back to a walk of `Humans/` (commit `63c3d28c`), but the other catalogue consumers still see nothing.

## Decision and approach

Decision [0044](../../../decisions/0044-catalogue-open-retry-notice.md):

1. A locked open (SQLite `DatabaseBusy` or `DatabaseLocked` only) is retried: 2 attempts, 1 s backoff, each with rusqlite's 5 s busy wait. Worst case about 11 s. Constants `CATALOGUE_OPEN_ATTEMPTS` and `CATALOGUE_OPEN_RETRY_BACKOFF` in `crates/opts-catalogue-service/src/open_retry.rs`.
2. Other open errors return at once.
3. When the retries are exhausted, startup logs one `ERROR` with the path and the cause, and shows a non-blocking toast in the game. Discovery and the menus stay off for the session, as before.
4. Not done: a re-open on a timer, and a worker-thread open. The owner decides these if the startup stall or a session without a catalogue remains a problem.

Test: `crates/opts-catalogue-service/tests/catalogue_open_retry.rs`.
