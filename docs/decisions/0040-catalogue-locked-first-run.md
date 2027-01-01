# 0040: The catalogue "database is locked" at first run is a concurrent writer, and the missing driver profile is a consequence of it

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | agent `agent/first-run-errors`, on the run log of 2026-12-02 (11:13 UTC) |
| **Scope** | `opts-catalogue-service` startup, `opts-catalogue` open, `opts-world-load` driver selection; the run log `game-run/run.log` |

## Context
A headless run of the game logged `cannot open catalogue database ... database is locked` at 11:13:38 UTC, then `cannot load the player character: no .hum profile in the installation`.

## Evidence
- **Timing.** The startup log line (`--autostart`) is at 33.471 and the error at 38.481: exactly 5.0 s. `rusqlite` opens every connection with a 5000 ms busy timeout (`rusqlite-0.43.0/src/inner_connection.rs:90`), so the open waited the full time for a writer and then failed. An open without a wait would fail at once.
- **Writer.** `catalogue.db-wal` holds 648 live frames (salt-matched) and none of them is a commit frame. So a write transaction was open and never committed, and its owner is gone (no process holds the file now). The last completed scan is recorded in `meta.last_scan_completed_at` = 2026-11-25 23:18:50 CET. The WAL was last written at 11:13:46 UTC, inside the run window.
- **Who.** The game process never wrote to the catalogue (its only open was the failed one), and no other OPTS log lines appear in the run window. The writer was another process that started a catalogue write (a discovery scan, e.g. `opts-catalogue/examples/scan_omsi.rs` or a second game instance). Its identity cannot be recovered from the logs.
- **Guard.** No single-instance guard exists in the crates (no lock file, `flock` or instance check).
- **Cascade (run-log line 89).** `start_catalogue_service` returns early when the open fails and never inserts the `CatalogueService` resource. `pick_driver_human` then returns `None` through `service?`, so the driver error follows. The install holds 61 `.hum` files, so the message was wrong. It is an OPTS bug, fixed in the `opts-world-load` change that lands with this decision (the driver is now picked from a walk of `Humans/` when the catalogue lists none).

## Classification
(a) is a **concurrency** case: a second writer held the catalogue for more than the 5 s wait. It is not an OPTS lookup bug. (b) is a consequence of (a), with an OPTS bug in its fallback, now fixed. (c) is decided separately in 0041.

## Decision
1. **No instance guard is added.** A second game window is not a supported workflow in the docs, and the writer that caused this one was not a game window. The fix would be a lock file for an outcome that a retry handles more cheaply. Revisit if two windows become a supported setup.
2. **The wait is kept at the 5 s default.** A regression test (`crates/opts-catalogue/src/tests/locking.rs`) holds a write lock for 300 ms and checks that `Catalogue::open` waits. It passes on the parent commit too: the test guards existing behaviour, it does not reproduce a bug.
3. **Open problem (OPTS-131).** When the open fails, startup gives up for the whole session: no discovery starts, the menus stay empty and no notice reaches the player. That is recorded in `docs/dev/issues/OPTS-131-catalogue-open-failure-not-retried.md`.
