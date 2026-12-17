//! The project manifest `project.opts.toml`: name, schema version and the next free object ID
//! (ADR-0059 §3, decision 0063 point 4). The file is UTF-8 with LF line endings.

use serde::{Deserialize, Serialize};

use crate::native_tile_toml::{ID_MAX, ID_MIN};

/// Schema version written to every project manifest.
pub const PROJECT_SCHEMA: u32 = 1;

/// The file name of the project manifest, at the root of a project.
pub const PROJECT_FILE: &str = "project.opts.toml";

fn schema() -> u32 {
    PROJECT_SCHEMA
}

fn first_id() -> u64 {
    ID_MIN
}

/// The project manifest. `next_free_id` is stored here, not derived at load (decision 0063).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectManifest {
    /// File schema version.
    #[serde(default = "schema")]
    pub schema: u32,
    /// Human-readable project name. Not empty.
    pub name: String,
    /// The next integer ID that a new object may take; within `1..=i64::MAX`.
    #[serde(default = "first_id")]
    pub next_free_id: u64,
}

/// A project manifest could not be read or written.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ManifestError {
    /// The text is not a valid manifest (syntax, or a field of the wrong type).
    #[error("project manifest does not parse: {0}")]
    Parse(String),
    /// The manifest cannot be written as TOML.
    #[error("project manifest does not serialise: {0}")]
    Write(String),
    /// The project name is empty or only whitespace.
    #[error("the project name is empty")]
    EmptyName,
    /// `next_free_id` is outside `1..=i64::MAX` (decision 0063).
    #[error("next_free_id {0} is outside 1 to i64::MAX (decision 0063)")]
    IdOutOfRange(u64),
}

impl ProjectManifest {
    /// A new manifest for a project called `name`, with the first ID free.
    ///
    /// # Errors
    /// [`ManifestError::EmptyName`] when the name is empty or only whitespace.
    pub fn new(name: &str) -> Result<Self, ManifestError> {
        let manifest = Self {
            schema: PROJECT_SCHEMA,
            name: name.to_string(),
            next_free_id: ID_MIN,
        };
        manifest.check()?;
        Ok(manifest)
    }

    fn check(&self) -> Result<(), ManifestError> {
        if self.name.trim().is_empty() {
            return Err(ManifestError::EmptyName);
        }
        if !(ID_MIN..=ID_MAX).contains(&self.next_free_id) {
            return Err(ManifestError::IdOutOfRange(self.next_free_id));
        }
        Ok(())
    }

    /// Reads a manifest from its TOML text.
    ///
    /// # Errors
    /// The text is not valid for this schema, the name is empty, or `next_free_id` is out of range.
    pub fn from_toml(text: &str) -> Result<Self, ManifestError> {
        let manifest: Self =
            toml::from_str(text).map_err(|e| ManifestError::Parse(e.to_string()))?;
        manifest.check()?;
        Ok(manifest)
    }

    /// Writes the manifest as TOML text (LF line endings).
    ///
    /// # Errors
    /// The manifest fails the checks of [`ProjectManifest::from_toml`], or cannot be serialised.
    pub fn to_toml(&self) -> Result<String, ManifestError> {
        self.check()?;
        toml::to_string(self).map_err(|e| ManifestError::Write(e.to_string()))
    }
}

#[cfg(test)]
#[path = "project_manifest_tests.rs"]
mod tests;
