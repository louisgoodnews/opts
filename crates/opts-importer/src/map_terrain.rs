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
mod tests {
    use super::*;

    fn terrain_bytes(cells: u32, heights: &[f32]) -> Vec<u8> {
        let mut out = cells.to_le_bytes().to_vec();
        for h in heights {
            out.extend_from_slice(&h.to_le_bytes());
        }
        out
    }

    #[test]
    fn a_height_grid_matches_the_parser_field_by_field() {
        let heights = [0.0, 1.5, -2.25, 3.0];
        let bytes = terrain_bytes(1, &heights);
        let parsed = MapTerrain::parse(&bytes).unwrap();
        let record = terrain_from_bytes(&bytes).unwrap();
        assert_eq!(record.grid_cells, parsed.grid_cells);
        assert_eq!(record.heights, parsed.heights);
        assert_eq!(record.heights, heights.to_vec());
    }

    #[test]
    fn a_truncated_height_grid_is_an_error() {
        assert!(terrain_from_bytes(&terrain_bytes(1, &[0.0, 1.0])).is_err());
    }

    #[test]
    fn a_water_record_matches_the_parser_field_by_field() {
        let mut bytes = 1u32.to_le_bytes().to_vec();
        for l in [0.5f32, 0.5, 1.25, -0.75] {
            bytes.extend_from_slice(&l.to_le_bytes());
        }
        let parsed = MapWater::parse(&bytes).unwrap();
        let record = water_from_bytes(&bytes).unwrap();
        assert_eq!(record.version, parsed.version);
        assert_eq!(record.levels, parsed.levels);
    }

    #[test]
    fn the_water_level_matches_the_parser_at_every_fraction() {
        let mut bytes = 1u32.to_le_bytes().to_vec();
        for l in [0.5f32, 0.5, 1.25, -0.75] {
            bytes.extend_from_slice(&l.to_le_bytes());
        }
        let parsed = MapWater::parse(&bytes).unwrap();
        let record = water_from_bytes(&bytes).unwrap();
        for i in 0..=10 {
            for j in 0..=10 {
                let (fx, fy) = (i as f32 / 10.0, j as f32 / 10.0);
                assert_eq!(record.level_at(fx, fy), parsed.level_at(fx, fy));
            }
        }
    }

    #[test]
    fn a_short_water_record_is_an_error() {
        assert!(water_from_bytes(&[0u8; 19]).is_err());
    }
}
