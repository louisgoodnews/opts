//! Locking tests of the catalogue: a second connection that holds the write lock briefly must
//! make the opener wait, not fail at once with `database is locked`.

use super::*;

#[test]
fn open_waits_for_a_writer_that_holds_the_catalogue_briefly() {
    let root = fixture();
    let db = root.join("cat.db");
    drop(Catalogue::open(&db).expect("first open creates the catalogue"));

    // Another connection (a discovery scan, a second game window) holds the write lock.
    let holder = rusqlite::Connection::open(&db).unwrap();
    holder
        .execute_batch("BEGIN IMMEDIATE; INSERT INTO meta(key,value) VALUES('lock-probe','1');")
        .unwrap();
    let release = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(300));
        holder.execute_batch("COMMIT").unwrap();
    });

    let opened = Catalogue::open(&db);
    release.join().unwrap();
    assert!(
        opened.is_ok(),
        "open must wait for the writer, but failed with: {:?}",
        opened.err()
    );
}
