//! Bevy asset loaders for OMSI `.sco` scenery objects and `.sli` spline profiles.

use super::{SceneryParseError, SplineProfile};
use bevy::asset::io::Reader;
use bevy::asset::{Asset, AssetLoader, LoadContext};
use bevy::reflect::TypePath;
use opts_model::SceneryRecord;
use thiserror::Error;

/// Errors that can occur when loading scenery object or spline assets.
#[derive(Debug, Error)]
pub enum SceneryLoaderError {
    /// An I/O error occurred while reading from the asset source.
    #[error("I/O error reading scenery asset: {0}")]
    Io(#[from] std::io::Error),

    /// Parsing failed within `opts-core` (spline profiles).
    #[error("Failed to parse scenery asset: {0}")]
    Parse(#[from] SceneryParseError),

    /// Parsing a `.sco` failed in `opts-importer`.
    #[error("Failed to parse scenery object: {0}")]
    Sco(String),
}

/// Bevy [`Asset`] wrapper for a parsed OMSI scenery object definition (`.sco`).
#[derive(Asset, TypePath, Debug, Clone)]
pub struct SceneryObjectAsset {
    /// The scenery object record of the `.sco`.
    pub object: SceneryRecord,
}

/// Bevy [`AssetLoader`] for OMSI `.sco` scenery object files.
#[derive(Default, TypePath)]
pub struct ScoAssetLoader;

impl AssetLoader for ScoAssetLoader {
    type Asset = SceneryObjectAsset;
    type Settings = ();
    type Error = SceneryLoaderError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &Self::Settings,
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let object = opts_importer::scenery::scenery_from_bytes(&bytes)
            .map_err(|e| SceneryLoaderError::Sco(e.0))?;
        Ok(SceneryObjectAsset { object })
    }

    fn extensions(&self) -> &[&str] {
        &["sco"]
    }
}

/// Bevy [`Asset`] wrapper for a parsed OMSI spline cross-section profile (`.sli`).
#[derive(Asset, TypePath, Debug, Clone)]
pub struct SplineProfileAsset {
    /// Parsed spline profile.
    pub profile: SplineProfile,
}

/// Bevy [`AssetLoader`] for OMSI `.sli` spline profile files.
#[derive(Default, TypePath)]
pub struct SliAssetLoader;

impl AssetLoader for SliAssetLoader {
    type Asset = SplineProfileAsset;
    type Settings = ();
    type Error = SceneryLoaderError;

    async fn load(
        &self,
        reader: &mut dyn Reader,
        _settings: &Self::Settings,
        _load_context: &mut LoadContext<'_>,
    ) -> Result<Self::Asset, Self::Error> {
        let mut bytes = Vec::new();
        reader.read_to_end(&mut bytes).await?;
        let profile = SplineProfile::parse(&bytes)?;
        Ok(SplineProfileAsset { profile })
    }

    fn extensions(&self) -> &[&str] {
        &["sli"]
    }
}
