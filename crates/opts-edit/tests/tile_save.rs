//! The atomic save with failure injection. Every test runs in a temporary directory under
//! `CARGO_TARGET_TMPDIR`, never in the system temporary folder.

use std::io;
use std::path::Path;

use opts_edit::io::{save_tile_with, write_atomic, AtomicFs, SaveStep, StdFs};
use opts_edit::{load_tile, save_tile, IoError};
use opts_model::{NativeObject, NativeTile};

/// The standard file system with one step that fails on purpose.
struct FaultyFs {
    fail_at: SaveStep,
}

fn injected() -> io::Error {
    io::Error::other("injected fault")
}

impl AtomicFs for FaultyFs {
    fn write_file(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if self.fail_at == SaveStep::Write {
            // A partial write, so the cleanup has something to remove.
            std::fs::write(path, &bytes[..bytes.len() / 2])?;
            return Err(injected());
        }
        StdFs.write_file(path, bytes)
    }

    fn sync_file(&self, path: &Path) -> io::Result<()> {
        if self.fail_at == SaveStep::Sync {
            return Err(injected());
        }
        StdFs.sync_file(path)
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        if self.fail_at == SaveStep::Rename {
            return Err(injected());
        }
        StdFs.rename(from, to)
    }

    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        if self.fail_at == SaveStep::SyncDir {
            return Err(injected());
        }
        StdFs.sync_dir(dir)
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        StdFs.remove_file(path)
    }
}

fn tile(id: u64, x: f32) -> NativeTile {
    NativeTile {
        objects: vec![NativeObject {
            id_code: id,
            sco_file: "Sceneryobjects/Generic/bench.sco".into(),
            position: [x, 0.0, 0.0],
            heading_deg: 0.0,
            pitch_deg: None,
            roll_deg: None,
            flag: 0,
            string_vars: Vec::new(),
        }],
        ..NativeTile::default()
    }
}

fn scratch() -> tempfile::TempDir {
    tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap()
}

#[test]
fn a_save_writes_the_tile_and_loads_back_equal() {
    let dir = scratch();
    let path = dir.path().join("tile_0_0.toml");
    let original = tile(42, 1.5);
    save_tile(&path, &original).unwrap();
    assert_eq!(load_tile(&path).unwrap(), original);
    assert!(!dir.path().join("tile_0_0.toml.tmp").exists());
}

#[test]
fn a_failed_step_before_the_rename_leaves_the_old_file_and_no_temporary_file() {
    for step in [SaveStep::Write, SaveStep::Sync, SaveStep::Rename] {
        let dir = scratch();
        let path = dir.path().join("tile.toml");
        let old = tile(1, 0.0);
        save_tile(&path, &old).unwrap();
        let before = std::fs::read(&path).unwrap();

        let err = save_tile_with(&FaultyFs { fail_at: step }, &path, &tile(1, 9.0))
            .expect_err("the injected fault must surface");
        assert!(
            matches!(&err, IoError::Save(f) if f.step == step),
            "step {step:?}: {err}"
        );
        assert_eq!(
            std::fs::read(&path).unwrap(),
            before,
            "step {step:?}: target kept"
        );
        assert!(
            !dir.path().join("tile.toml.tmp").exists(),
            "step {step:?}: temp removed"
        );
        assert_eq!(load_tile(&path).unwrap(), old);
    }
}

#[test]
fn a_failed_write_with_no_old_file_creates_nothing() {
    let dir = scratch();
    let path = dir.path().join("new_tile.toml");
    let result = save_tile_with(
        &FaultyFs {
            fail_at: SaveStep::Write,
        },
        &path,
        &tile(3, 0.0),
    );
    assert!(result.is_err());
    assert!(!path.exists());
    assert!(!dir.path().join("new_tile.toml.tmp").exists());
}

#[test]
fn a_failed_directory_sync_happens_after_the_new_contents_are_in_place() {
    let dir = scratch();
    let path = dir.path().join("tile.toml");
    let new = tile(5, 7.0);
    let err = save_tile_with(
        &FaultyFs {
            fail_at: SaveStep::SyncDir,
        },
        &path,
        &new,
    )
    .expect_err("the directory sync fault must surface");
    assert!(matches!(&err, IoError::Save(f) if f.step == SaveStep::SyncDir));
    assert_eq!(
        load_tile(&path).unwrap(),
        new,
        "the rename had already happened"
    );
}

#[test]
fn an_invalid_tile_is_refused_before_any_file_is_touched() {
    let dir = scratch();
    let path = dir.path().join("bad.toml");
    let err = save_tile(&path, &tile(u64::MAX, 0.0)).expect_err("id above i64::MAX");
    assert!(matches!(err, IoError::Format(_)), "{err}");
    assert!(!path.exists());
    assert!(!dir.path().join("bad.toml.tmp").exists());
}

#[test]
fn write_atomic_rejects_a_path_without_a_file_name() {
    let err = write_atomic(&StdFs, Path::new("/"), b"x").expect_err("no file name");
    assert_eq!(err.step, SaveStep::Write);
}

#[test]
fn loading_a_missing_file_is_a_read_error() {
    let dir = scratch();
    let err = load_tile(&dir.path().join("absent.toml")).expect_err("no such file");
    assert!(matches!(err, IoError::Read { .. }), "{err}");
}
