# ISS-131: A failed catalogue open leaves the session without a catalogue and without discovery

| Field | Value |
| :--- | :--- |
| **Issue** | ISS-131 (first-run log review, 2026-12-02) |
| **Severity** | minor (the game runs; menus and the driver lookup lose the catalogue for the session) |
| **Milestone** | none yet; to be assigned by the owner |
| **Status** | open |

## Problem

`start_catalogue_service` opens the catalogue once at startup. If the open fails (for example `database is locked` after the 5 s busy wait, [decision 0040](../../decisions/0040-catalogue-locked-first-run.md)), it logs an error and returns. The `CatalogueService` resource is never inserted, so:

- no discovery starts, even when the catalogue is stale;
- the menus stay empty until the next launch;
- the player sees no notice (only the error log line).

The driver profile now falls back to a walk of `Humans/` (commit `63c3d28c`), but the other catalogue consumers still see nothing.

## Proposed approach (not started)

Retry the open on a timer (or when the menus are opened) and show a toast when it succeeds or keeps failing. Decide the retry period with the owner.
