# 0044: A locked catalogue is retried a bounded number of times at startup, then the player gets a notice

| Field | Value |
| :--- | :--- |
| **Status** | decided |
| **Date** | 2026-12-02 |
| **Decided by** | agent `agent/iss-131-retry`, for OPTS-131; the coordinator reviews the choice |
| **Scope** | `opts-catalogue-service` startup (`open_catalogue_with_retry`, `start_catalogue_service`); `opts-catalogue` open unchanged |

## Context
[OPTS-131](../planning/issues/bugs/OPTS-131-catalogue-open-failure-not-retried.md): the first-run log showed `database is locked` after the 5 s busy wait of one open (decision 0040 (on branch `agent/first-run-errors`, not yet on master), on `agent/first-run-errors`). Startup logged the error and returned. No catalogue service was inserted, so no discovery ran, the menus stayed empty, and the player saw nothing but a log line.

Every `Catalogue::open` writes (`schema::prepare` runs `INSERT ... ON CONFLICT` on `meta`), so a second connection that holds the write lock makes the open wait for the full busy timeout and then fail.

## Decision
1. **Bounded retry, lock errors only.** `open_catalogue_with_retry` makes `CATALOGUE_OPEN_ATTEMPTS` = 2 attempts with `CATALOGUE_OPEN_RETRY_BACKOFF` = 1 s between them. A retry happens only when the error is SQLite `DatabaseBusy` or `DatabaseLocked`. Any other error (corruption, a newer schema, permissions) returns at once.
2. **The bound is about 11 s.** Each attempt keeps rusqlite's 5000 ms busy timeout, which decision 0040 kept. Worst case: 5 s + 1 s + 5 s. Three attempts at 5 s each take 15 s before any backoff, which is at the limit set in OPTS-131 and over it with the backoffs. The busy timeout is not shortened: 0040 decided to keep it, and a shorter wait would change the first-run behaviour that 0040 measured.
3. **A typed error when retries are exhausted.** The function returns the `opts_catalogue::Error` of the last attempt (`Error::Db` with the SQLite code). Its caller decides what the player sees.
4. **One clear log line and one notice.** When the open is given up, `start_catalogue_service` logs one `ERROR` naming the catalogue path and the cause, and spawns a non-blocking toast (the `ToastBuilder` already used for the discovery result). The toast says the catalogue is in use by another process and the menus stay empty this session. The session keeps running without the catalogue, as before.
5. **Startup still returns without the service.** Discovery and the menus stay off for the session when the retry fails. This decision makes the failure visible and handles a short lock; it does not add a later re-open on a timer. A timer would be a new behaviour with its own cost (a polling system, a second open while the game runs), and the owner has not asked for it.
6. **Blocking at startup is accepted.** The retry runs in the startup system on the main thread, as the single open did. It adds at most about 6 s to the 5 s the failed open already took. Moving the open to a worker thread is the follow-up if the owner finds the stall at start-up too long.

## Tests
`crates/opts-catalogue-service/tests/catalogue_open_retry.rs`, against the temporary directory `CARGO_TARGET_TMPDIR`:
- `open_succeeds_when_the_writer_releases_after_the_busy_timeout`: a writer holds the lock for 5.5 s, longer than one busy timeout. The open must succeed. On the parent commit (one attempt) it fails with `database is locked`.
- `open_gives_a_typed_lock_error_after_a_bounded_wait_when_the_lock_is_never_released`: the lock is never released. The open returns `Error::Db` with a busy or locked code after less than 15 s.
- `a_corrupt_file_is_not_retried`: a non-database file fails at once.

The notice itself is a bevy system branch and is not run by a test; the message text is built by a function that the review can read.

## Milestone (answer to OPTS-131, owner question)
No open milestone covers catalogue startup. The closest is phase 9: [M-0088](../src/roadmap/phase-9/M-0088.md) moved catalogue work off the main thread for the Content page. The item stays under phase 9 as a bug, not a new milestone. No milestone page was changed.

## Consequences
- A second writer that holds the catalogue for longer than about 11 s still leaves the session without a catalogue. The player now sees the notice.
- The retry is not a fix for a writer that never commits (the uncommitted WAL tail in 0040). That needs the writer to be found, which 0040 left open.
