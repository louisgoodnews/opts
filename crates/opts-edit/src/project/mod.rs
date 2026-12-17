//! A project: `project.opts.toml`, the `content/` folder of native tiles, and `.opts-editor/`
//! with the journal and the backups ([files and fidelity §4](../../../../docs/src/editor/files-and-fidelity.md)).
//! The project never writes into an OMSI installation.

mod backup;
mod error;
pub mod journal;
mod recover;
mod save;

use std::path::{Path, PathBuf};

use opts_model::{ProjectManifest, PROJECT_FILE};

pub use error::ProjectError;
pub use journal::{JournalEntry, JOURNAL_FILE};
pub use recover::{recover, Recovered, RecoveryReport};
pub use save::{save_tile_journaled, save_tile_journaled_with};

/// The folder of native tiles, relative to the project root.
pub const CONTENT_DIR: &str = "content";
/// The folder of the editor's own bookkeeping, relative to the project root.
pub const EDITOR_DIR: &str = ".opts-editor";

/// Longest tile name, in characters.
const NAME_MAX: usize = 64;

/// Whether `name` is a plain tile name: 1 to 64 letters, digits, `-` or `_`.
#[must_use]
pub fn valid_tile_name(name: &str) -> bool {
    (1..=NAME_MAX).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// An open project. Its manifest is checked when it is read; its tiles are checked when loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct Project {
    root: PathBuf,
    manifest: ProjectManifest,
}

impl Project {
    /// Creates a project in `root` (the folder must exist and must not be a project yet).
    ///
    /// # Errors
    /// The folder already holds a manifest, the name is empty, or a file cannot be written.
    pub fn create(root: &Path, name: &str) -> Result<Self, ProjectError> {
        let manifest = ProjectManifest::new(name)?;
        let manifest_path = root.join(PROJECT_FILE);
        if manifest_path.exists() {
            return Err(error::file_err(
                &manifest_path,
                std::io::Error::from(std::io::ErrorKind::AlreadyExists),
            ));
        }
        for dir in [
            root.join(CONTENT_DIR),
            root.join(EDITOR_DIR).join("backups"),
        ] {
            std::fs::create_dir_all(&dir).map_err(|e| error::file_err(&dir, e))?;
        }
        let text = manifest.to_toml()?;
        save::write_synced(&manifest_path, text.as_bytes())?;
        save::write_synced(&root.join(JOURNAL_FILE), b"")?;
        Ok(Self {
            root: root.to_path_buf(),
            manifest,
        })
    }

    /// Opens the project in `root` and recovers any save that did not finish.
    ///
    /// # Errors
    /// The folder is not a project, its manifest is invalid, or recovery fails.
    pub fn open(root: &Path) -> Result<(Self, RecoveryReport), ProjectError> {
        let manifest_path = root.join(PROJECT_FILE);
        let text = match std::fs::read_to_string(&manifest_path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(ProjectError::NotAProject(root.to_path_buf()))
            }
            Err(e) => return Err(error::file_err(&manifest_path, e)),
        };
        let project = Self {
            root: root.to_path_buf(),
            manifest: ProjectManifest::from_toml(&text)?,
        };
        let report = recover(&project)?;
        Ok((project, report))
    }

    /// The project folder.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The project manifest as it was read.
    #[must_use]
    pub fn manifest(&self) -> &ProjectManifest {
        &self.manifest
    }

    /// The file of a tile: `content/<name>.toml`.
    ///
    /// # Errors
    /// The name is not a plain file name.
    pub fn tile_path(&self, name: &str) -> Result<PathBuf, ProjectError> {
        if !valid_tile_name(name) {
            return Err(ProjectError::BadName(name.to_string()));
        }
        Ok(self.root.join(CONTENT_DIR).join(format!("{name}.toml")))
    }
}
