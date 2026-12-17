//! Shared helpers for the project recovery tests: a file system killed at one step, a sample tile
//! and a fresh project in a temporary directory under `CARGO_TARGET_TMPDIR`.

#![allow(dead_code)]

use std::io;
use std::path::Path;

use opts_edit::io::{AtomicFs, SaveStep, StdFs};
use opts_edit::Project;
use opts_model::{NativeObject, NativeTile};

/// The standard file system, killed at one step.
pub struct Killed {
    pub at: SaveStep,
}

impl AtomicFs for Killed {
    fn write_file(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if self.at == SaveStep::Write {
            std::fs::write(path, &bytes[..bytes.len() / 2])?;
            return Err(io::Error::other("killed"));
        }
        StdFs.write_file(path, bytes)
    }
    fn sync_file(&self, path: &Path) -> io::Result<()> {
        if self.at == SaveStep::Sync {
            return Err(io::Error::other("killed"));
        }
        StdFs.sync_file(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        if self.at == SaveStep::Rename {
            return Err(io::Error::other("killed"));
        }
        StdFs.rename(from, to)
    }
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        if self.at == SaveStep::SyncDir {
            return Err(io::Error::other("killed"));
        }
        StdFs.sync_dir(dir)
    }
    fn remove_file(&self, _path: &Path) -> io::Result<()> {
        Ok(())
    }
}

/// A one-object tile whose object sits at `x`.
pub fn tile(x: f32) -> NativeTile {
    NativeTile {
        objects: vec![NativeObject {
            id_code: 7,
            sco_file: "scenery/a.sco".into(),
            position: [x, 0.0, 0.0],
            heading_deg: 0.0,
            pitch_deg: None,
            roll_deg: None,
            flag: 0,
            string_vars: vec![],
        }],
        ..NativeTile::default()
    }
}

/// A new project named `name` in a fresh temporary directory, kept alive by the returned guard.
pub fn fresh(name: &str) -> (tempfile::TempDir, Project) {
    let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
    std::fs::create_dir_all(base).expect("target tmp exists");
    let dir = tempfile::tempdir_in(base).expect("temp dir");
    let root = dir.path().join(name);
    std::fs::create_dir_all(&root).expect("project dir");
    let project = Project::create(&root, name).expect("creates");
    (dir, project)
}
