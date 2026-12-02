//! Bounded retry of the catalogue open at startup (ISS-131, decision 0042).
//!
//! Every open writes to the catalogue, so a second writer that holds the lock for longer than
//! one busy wait makes the open fail with `database is locked`. The open is retried a bounded
//! number of times for that error only; other errors return at once, and an exhausted retry
//! returns the last error to the caller, which logs it and shows the player a notice.

use std::path::Path;
use std::thread;
use std::time::Duration;

use opts_bevy::bevy::prelude::warn;
use opts_catalogue::{Catalogue, Error};

/// Attempts made before a locked catalogue is given up (decision 0042). Each attempt waits
/// rusqlite's 5 s busy timeout. Two attempts keep the whole wait under 15 s (about 11 s); three
/// would be at or over that limit.
pub const CATALOGUE_OPEN_ATTEMPTS: u32 = 2;

/// Pause between two attempts, after the failed attempt's busy wait.
pub const CATALOGUE_OPEN_RETRY_BACKOFF: Duration = Duration::from_secs(1);

/// Opens the catalogue at `db_path`, retrying while another writer holds the lock.
///
/// Only a busy or locked database is retried, at most [`CATALOGUE_OPEN_ATTEMPTS`] times with
/// [`CATALOGUE_OPEN_RETRY_BACKOFF`] between attempts. Corruption, a newer schema or a permission
/// error returns on the first attempt.
///
/// # Errors
/// Returns the error of the last attempt: `Error::Db` with a busy or locked code when the lock
/// was never released, or any other open error at once.
pub fn open_catalogue_with_retry(db_path: &Path) -> Result<Catalogue, Error> {
    let mut attempt = 1;
    loop {
        match Catalogue::open(db_path) {
            Err(e) if is_lock_error(&e) && attempt < CATALOGUE_OPEN_ATTEMPTS => {
                warn!(
                    attempt,
                    path = %db_path.display(),
                    "catalogue is locked by another writer; retrying the open"
                );
                thread::sleep(CATALOGUE_OPEN_RETRY_BACKOFF);
                attempt += 1;
            }
            other => return other,
        }
    }
}

/// True for the SQLite busy and locked codes, the only errors an open retries.
fn is_lock_error(e: &Error) -> bool {
    matches!(
        e,
        Error::Db(rusqlite::Error::SqliteFailure(f, _))
            if matches!(
                f.code,
                rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
            )
    )
}
