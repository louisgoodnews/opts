//! Part manifests and validation helpers for [`crate::pack`].

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::pack::{PackError, PackManifest, VehicleManifest, PACK_SCHEMA};

/// Named attachment slot declared on a part mesh.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartSlot {
    /// Slot identifier.
    pub name: String,
    /// Slot role (for example `"articulation_joint"` or `"trolley_poles"`).
    pub kind: String,
    /// Anchor node name inside the `.glb` mesh.
    pub anchor: String,
}

/// Acoustic or logical port exposed by a part.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartPort {
    /// Channel or port identifier (for example `"door_1.open"`).
    pub name: String,
    /// Port role (for example `"acoustic_portal"`).
    pub kind: String,
    /// Room pair connected by an acoustic portal.
    #[serde(default)]
    pub rooms: Vec<String>,
}

/// Part manifest (`parts/*.toml`) binding a UUID to a `.glb` mesh.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PartManifest {
    /// Deterministic UUIDv5 identifying the part.
    pub uuid: String,
    /// Pack-relative path to the `.glb` mesh file.
    pub mesh: String,
    /// Local origin offset in metres `[x, y, z]`.
    pub origin: [f32; 3],
    /// Declared attachment slots.
    #[serde(default)]
    pub slots: Vec<PartSlot>,
    /// Declared logical/acoustic ports.
    #[serde(default)]
    pub ports: Vec<PartPort>,
    /// Animation channels expected in glTF extras.
    #[serde(default)]
    pub motion_channels: Vec<String>,
}

impl PackManifest {
    /// Parse a `pack.toml` string and validate invariants.
    pub fn from_toml(src: &str) -> Result<Self, PackError> {
        let manifest: Self = toml::from_str(src)?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Serialize to a pretty TOML string.
    pub fn to_toml(&self) -> Result<String, PackError> {
        Ok(toml::to_string_pretty(self)?)
    }

    /// Validate schema version, identifiers, and relative paths.
    pub fn validate(&self) -> Result<(), PackError> {
        if self.format_version != PACK_SCHEMA {
            return Err(PackError::UnsupportedVersion {
                found: self.format_version,
                expected: PACK_SCHEMA,
            });
        }
        require_non_empty("id", &self.id)?;
        require_non_empty("maker", &self.maker)?;
        for path in [
            &self.roots.vehicles,
            &self.roots.assets,
            &self.roots.scripts,
            &self.roots.repaints,
        ] {
            require_relative_path(path)?;
        }
        Ok(())
    }
}

impl VehicleManifest {
    /// Parse a `vehicle.toml` string and validate invariants.
    pub fn from_toml(src: &str) -> Result<Self, PackError> {
        let manifest: Self = toml::from_str(src)?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validate identifiers, `.vbl` requirement, and relative paths.
    pub fn validate(&self) -> Result<(), PackError> {
        require_non_empty("uuid", &self.uuid)?;
        require_non_empty("id", &self.id)?;
        require_non_empty("badge", &self.badge)?;
        require_relative_path(&self.behaviour.source)?;
        if !self.behaviour.source.ends_with(".vbl") {
            return Err(PackError::InvalidPath(self.behaviour.source.clone()));
        }
        if let Some(acoustics) = &self.behaviour.acoustics {
            require_relative_path(acoustics)?;
        }
        require_relative_path(&self.root_part)?;
        for att in &self.attachments {
            require_relative_path(&att.part)?;
        }
        Ok(())
    }

    /// Verify that all supplied parts have unique UUIDs and cover `expected_uuids`.
    pub fn validate_parts(&self, parts: &[PartManifest]) -> Result<(), PackError> {
        let mut seen = HashSet::new();
        for part in parts {
            part.validate()?;
            if !seen.insert(part.uuid.as_str()) {
                return Err(PackError::DuplicateUuid(part.uuid.clone()));
            }
        }
        for expected in &self.expected_uuids {
            if !seen.contains(expected.as_str()) {
                return Err(PackError::MissingUuid(expected.clone()));
            }
        }
        Ok(())
    }
}

impl PartManifest {
    /// Parse a `parts/*.toml` string and validate invariants.
    pub fn from_toml(src: &str) -> Result<Self, PackError> {
        let manifest: Self = toml::from_str(src)?;
        manifest.validate()?;
        Ok(manifest)
    }

    /// Validate UUID and mesh path.
    pub fn validate(&self) -> Result<(), PackError> {
        require_non_empty("uuid", &self.uuid)?;
        require_relative_path(&self.mesh)
    }
}

fn require_non_empty(field: &'static str, value: &str) -> Result<(), PackError> {
    if value.trim().is_empty() {
        return Err(PackError::EmptyField(field));
    }
    Ok(())
}

fn require_relative_path(path: &str) -> Result<(), PackError> {
    if path.trim().is_empty()
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.split(['/', '\\']).any(|seg| seg == "..")
    {
        return Err(PackError::InvalidPath(path.to_owned()));
    }
    Ok(())
}
