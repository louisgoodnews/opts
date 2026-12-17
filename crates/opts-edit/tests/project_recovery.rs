//! A save killed mid-write recovers (S3 exit criterion). Every test runs in a temporary directory
//! under `CARGO_TARGET_TMPDIR`.
//!
//! A "kill" is simulated by a file system whose failing step leaves its partial output behind and
//! does not clean up (`remove_file` does nothing), as a dead process would not clean up either.

mod recovery_support;

use opts_edit::io::{load_tile, SaveStep};
use opts_edit::project::{journal, save_tile_journaled, save_tile_journaled_with};
use opts_edit::Project;

use recovery_support::{fresh, tile, Killed};

#[test]
fn killed_save_recovers_at_every_step() {
    for at in [
        SaveStep::Write,
        SaveStep::Sync,
        SaveStep::Rename,
        SaveStep::SyncDir,
    ] {
        let (_dir, project) = fresh("kill");
        let old = tile(1.0);
        save_tile_journaled(&project, "a", &old).expect("first save");
        let target = project.tile_path("a").expect("path");
        let new = tile(2.0);
        assert!(save_tile_journaled_with(&Killed { at }, &project, "a", &new).is_err());

        let (reopened, report) = Project::open(project.root()).expect("opens and recovers");
        assert_eq!(report.recovered.len(), 1, "step {at:?}");
        let loaded = load_tile(&target).expect("target is a valid tile");
        assert!(loaded == old || loaded == new, "step {at:?}");
        assert!(!target.with_extension("toml.tmp").exists(), "step {at:?}");
        assert!(journal::unfinished(&journal::read(reopened.root()).expect("reads")).is_empty());
    }
}

#[test]
fn leftover_temp_file_is_removed_and_reported() {
    let (_dir, project) = fresh("tmp");
    save_tile_journaled(&project, "a", &tile(1.0)).expect("save");
    let target = project.tile_path("a").expect("path");
    assert!(
        save_tile_journaled_with(&Killed { at: SaveStep::Sync }, &project, "a", &tile(2.0))
            .is_err()
    );
    assert!(target.with_extension("toml.tmp").exists());
    let (_, report) = Project::open(project.root()).expect("opens");
    assert!(report.recovered[0].temp_removed);
    assert!(!report.recovered[0].restored_from_backup);
}

#[test]
fn first_save_killed_leaves_no_tile_and_recovers() {
    let (_dir, project) = fresh("first");
    assert!(save_tile_journaled_with(
        &Killed {
            at: SaveStep::Write
        },
        &project,
        "b",
        &tile(1.0)
    )
    .is_err());
    let (_, report) = Project::open(project.root()).expect("opens");
    assert_eq!(report.recovered.len(), 1);
    assert!(!project.tile_path("b").expect("path").exists());
}
