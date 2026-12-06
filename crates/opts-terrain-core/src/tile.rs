//! The tile terrain: a height grid with its cell size, and the height of the drawn ground at a
//! tile-local point.

use crate::cut::TerrainCut;
use opts_model::MapTerrainRecord;

/// A tile's terrain grid with the size of its cells (`TileGrid::cell` of the tile's row): what
/// every height consumer samples.
#[derive(Debug, Clone, PartialEq)]
pub struct TileTerrain {
    /// The height grid.
    pub grid: MapTerrainRecord,
    /// Edge of one cell (m).
    pub cell: f32,
    /// The strips of aligned splines the terrain is shaped to ([`crate::cut`]), when there are any.
    pub cut: Option<std::sync::Arc<TerrainCut>>,
}

impl TileTerrain {
    /// A grid with cells of `cell` metres.
    #[must_use]
    pub fn new(grid: MapTerrainRecord, cell: f32) -> Self {
        Self {
            grid,
            cell,
            cut: None,
        }
    }

    /// The same terrain shaped to the aligned strips of `cut` (none when it is empty).
    #[must_use]
    pub fn with_cut(mut self, cut: TerrainCut) -> Self {
        self.cut = (!cut.is_empty()).then(|| std::sync::Arc::new(cut));
        self
    }

    /// Ground height at tile-local `(x, y)` metres, as drawn: an aligned strip's where one lies,
    /// else the grid's ([`terrain_height`]).
    #[must_use]
    pub fn height(&self, x: f32, y: f32) -> f32 {
        self.cut
            .as_ref()
            .and_then(|c| c.height(x, y))
            .unwrap_or_else(|| terrain_height(&self.grid, self.cell, x, y))
    }
}

/// Height of a tile's terrain at tile-local `(x, y)` metres, interpolated on the triangles the
/// mesh is drawn with (cell `(i, j)` splits into `(i,j) (i+1,j) (i,j+1)` and
/// `(i+1,j) (i+1,j+1) (i,j+1)`), so objects, lanes and vehicles stand on the drawn ground.
/// Points outside the grid take the height at the nearest border.
#[must_use]
pub fn terrain_height(terrain: &MapTerrainRecord, cell: f32, x: f32, y: f32) -> f32 {
    let n = terrain.grid_cells as usize;
    let dim = n + 1;
    if n == 0 || terrain.heights.len() < dim * dim {
        return 0.0;
    }
    let gx = (x / cell).clamp(0.0, n as f32);
    let gy = (y / cell).clamp(0.0, n as f32);
    let (i, j) = ((gx as usize).min(n - 1), (gy as usize).min(n - 1));
    let (u, w) = (gx - i as f32, gy - j as f32);
    let h = |i: usize, j: usize| terrain.heights[j * dim + i];
    if u + w <= 1.0 {
        let a = h(i, j);
        a + (h(i + 1, j) - a) * u + (h(i, j + 1) - a) * w
    } else {
        let d = h(i + 1, j + 1);
        d + (h(i, j + 1) - d) * (1.0 - u) + (h(i + 1, j) - d) * (1.0 - w)
    }
}
