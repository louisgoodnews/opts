//! The project under damage: a restored target from its backup, clean saves that keep one backup,
//! and a torn journal tail with refused tile names. Every test runs in a temporary directory under
//! `CARGO_TARGET_TMPDIR`.

mod recovery_support;

use opts_edit::io::{load_tile, SaveStep};
use opts_edit::project::{journal, save_tile_journaled, save_tile_journaled_with, JournalEntry};
use opts_edit::Project;

use recovery_support::{fresh, tile, Killed};

#[test]
fn damaged_target_is_restored_from_backup() {
    let (_dir, project) = fresh("backup");
    let old = tile(1.0);
    save_tile_journaled(&project, "a", &old).expect("first save");
    let target = project.tile_path("a").expect("path");
    assert!(save_tile_journaled_with(
        &Killed {
            at: SaveStep::SyncDir
        },
        &project,
        "a",
        &tile(2.0)
    )
    .is_err());
    std::fs::write(&target, "objec").expect("damage the target");
    let (_, report) = Project::open(project.root()).expect("opens");
    assert!(report.recovered[0].restored_from_backup);
    assert_eq!(load_tile(&target).expect("restored"), old);
}

#[test]
fn completed_saves_leave_no_unfinished_entries_and_keep_backups() {
    let (_dir, project) = fresh("clean");
    save_tile_journaled(&project, "a", &tile(1.0)).expect("save");
    save_tile_journaled(&project, "a", &tile(2.0)).expect("save again");
    let entries = journal::read(project.root()).expect("reads");
    assert!(matches!(entries.last(), Some(JournalEntry::Commit { .. })));
    let backup_count = std::fs::read_dir(project.root().join(".opts-editor/backups"))
        .expect("backups dir")
        .count();
    assert_eq!(backup_count, 1);
    let (_, report) = Project::open(project.root()).expect("opens");
    assert!(report.recovered.is_empty());
}

#[test]
fn torn_journal_tail_is_ignored_and_bad_names_are_refused() {
    let (_dir, project) = fresh("torn");
    save_tile_journaled(&project, "a", &tile(1.0)).expect("save");
    std::fs::write(
        project.root().join(journal::JOURNAL_FILE),
        "begin\t9\ta\t-\ncommit\t9\ncommit\t1\nbegin\t2\ta",
    )
    .expect("write journal");
    assert!(journal::read(project.root()).is_ok());
    assert!(save_tile_journaled(&project, "../evil", &tile(1.0)).is_err());
    assert!(project.tile_path("a/b").is_err());
}
