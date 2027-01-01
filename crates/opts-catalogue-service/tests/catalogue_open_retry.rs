//! Startup open of the catalogue under a writer that holds the write lock (OPTS-131).
//!
//! Every open writes to the catalogue (schema prepare), so a writer holding the lock makes it
//! wait for rusqlite's 5000 ms busy timeout. Integration test so that `CARGO_TARGET_TMPDIR` is set.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use opts_catalogue::{Catalogue, Error};
use opts_catalogue_service::open_catalogue_with_retry;

/// Creates a catalogue in a fresh temporary directory below `CARGO_TARGET_TMPDIR`.
fn fresh_catalogue() -> (tempfile::TempDir, PathBuf) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).expect("target tmp dir");
    let dir = tempfile::tempdir_in(base).expect("temp dir");
    let db = dir.path().join("catalogue.db");
    drop(Catalogue::open(&db).expect("first open creates the catalogue"));
    (dir, db)
}

/// A second connection that holds the write lock until it is released.
struct Holder {
    release: Sender<()>,
    thread: JoinHandle<()>,
}

impl Holder {
    /// Takes the write lock of `db`; it is released after `hold` or when [`Holder::release`] runs.
    fn take(db: &Path, hold: Duration) -> Self {
        let conn = rusqlite::Connection::open(db).expect("holder connection");
        conn.execute_batch(
            "BEGIN IMMEDIATE; INSERT INTO meta(key,value) VALUES('lock-probe','1');",
        )
        .expect("holder takes the write lock");
        let (release, wait) = mpsc::channel::<()>();
        let thread = thread::spawn(move || {
            let _ = wait.recv_timeout(hold);
            conn.execute_batch("ROLLBACK").expect("holder releases");
        });
        Self { release, thread }
    }

    fn release(self) {
        let _ = self.release.send(());
        self.thread.join().expect("holder thread");
    }
}

#[test]
fn open_succeeds_when_the_writer_releases_after_the_busy_timeout() {
    let (_dir, db) = fresh_catalogue();
    // Longer than the 5 s busy timeout of one attempt, shorter than the retry window.
    let holder = Holder::take(&db, Duration::from_millis(5500));

    let opened = open_catalogue_with_retry(&db);
    holder.release();
    assert!(
        opened.is_ok(),
        "open must succeed once the writer released, but failed with: {:?}",
        opened.err()
    );
}

#[test]
fn open_gives_a_typed_lock_error_after_a_bounded_wait_when_the_lock_is_never_released() {
    let (_dir, db) = fresh_catalogue();
    let holder = Holder::take(&db, Duration::from_secs(60));

    let started = Instant::now();
    let opened = open_catalogue_with_retry(&db);
    let elapsed = started.elapsed();
    holder.release();

    assert!(
        matches!(
            &opened,
            Err(Error::Db(rusqlite::Error::SqliteFailure(e, _)))
                if e.code == rusqlite::ErrorCode::DatabaseBusy
                    || e.code == rusqlite::ErrorCode::DatabaseLocked
        ),
        "expected a busy or locked error, got: {:?}",
        opened.as_ref().err()
    );
    assert!(
        elapsed < Duration::from_secs(15),
        "the retry must be bounded under 15 s, took {elapsed:?}"
    );
}

#[test]
fn a_corrupt_file_is_not_retried() {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).expect("target tmp dir");
    let dir = tempfile::tempdir_in(base).expect("temp dir");
    let db = dir.path().join("catalogue.db");
    std::fs::write(&db, vec![b'x'; 8192]).expect("corrupt file");

    let started = Instant::now();
    let opened = open_catalogue_with_retry(&db);
    let elapsed = started.elapsed();

    assert!(opened.is_err(), "a corrupt file must not open");
    assert!(
        elapsed < Duration::from_secs(2),
        "a corrupt file must fail at once, not after the lock retry; took {elapsed:?}"
    );
}
