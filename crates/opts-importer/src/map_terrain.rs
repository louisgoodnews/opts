//! Terrain and water scan (M-0177 S6): parses one `.map.terrain` height grid or one `.map.water`
//! level record with `opts-omsi` and returns the native records of `opts-model`.

use opts_model::{MapTerrainRecord, MapWaterRecord};
use opts_omsi::formats::map::{MapTerrain, MapWater};

use crate::ScanError;

/// Parses the bytes of a `.map.terrain` file into a [`MapTerrainRecord`].
///
/// # Errors
/// The bytes are not a readable height grid.
pub fn terrain_from_bytes(bytes: &[u8]) -> Result<MapTerrainRecord, ScanError> {
    let terrain = MapTerrain::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(terrain_from_parsed(&terrain))
}

/// Parses the bytes of a `.map.water` file into a [`MapWaterRecord`].
///
/// # Errors
/// The bytes are not a readable water record.
pub fn water_from_bytes(bytes: &[u8]) -> Result<MapWaterRecord, ScanError> {
    let water = MapWater::parse(bytes).map_err(|e| ScanError(e.to_string()))?;
    Ok(water_from_parsed(&water))
}

/// Copies a parsed height grid into the record, field by field.
#[must_use]
pub fn terrain_from_parsed(t: &MapTerrain) -> MapTerrainRecord {
    MapTerrainRecord {
        grid_cells: t.grid_cells,
        heights: t.heights.clone(),
    }
}

/// Copies a parsed water record into the record, field by field.
#[must_use]
pub fn water_from_parsed(w: &MapWater) -> MapWaterRecord {
    MapWaterRecord {
        version: w.version,
        levels: w.levels,
    }
}

#[cfg(test)]
#[path = "map_terrain/tests/unit.rs"]
mod tests;
