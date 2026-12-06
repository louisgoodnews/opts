//! The terrain and water records of a map tile (M-0177 S6): the height grid of `.map.terrain` and
//! the corner levels of `.map.water`, as plain values copied from the parser.

/// The height grid of one map tile (`.map.terrain`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapTerrainRecord {
    /// Number of grid cells per edge (typically 60).
    pub grid_cells: u32,
    /// Elevation heights in metres, row-major with `grid_cells + 1` vertices per row.
    pub heights: Vec<f32>,
}

/// The water levels at the four corners of one map tile (`.map.water`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapWaterRecord {
    /// Water record version (typically 1).
    pub version: u32,
    /// Water level in metres at the corners: south-west, south-east, north-west, north-east.
    pub levels: [f32; 4],
}

impl MapWaterRecord {
    /// Water level at fractional tile position `(fx, fy)` in `0..=1` (x east, y north), the
    /// bilinear blend of the four corner levels. The same formula as the parser's
    /// `MapWater::level_at`; `opts-importer` tests the two against each other.
    #[must_use]
    pub fn level_at(&self, fx: f32, fy: f32) -> f32 {
        let [sw, se, nw, ne] = self.levels;
        let south = sw + (se - sw) * fx;
        let north = nw + (ne - nw) * fx;
        south + (north - south) * fy
    }
}
