//! A bench-local CSR (compressed sparse row) grid over a bounded domain: one array of box
//! indices, one array of offsets per cell. Built in two passes (count, then fill).

use glam::Vec2;
use opts_collision::Obb;

use super::QueryGrid;

/// Cells per axis. The domain covers `[-cell, (NX - 1) * cell)` with `ORIGIN_CELL` as the offset.
const NX: i32 = 64;
/// Cell index offset, so boxes that reach below zero still land in a cell.
const ORIGIN_CELL: i32 = 1;

/// Static boxes in a CSR grid: `start[c]..start[c + 1]` indexes `items` for cell `c`.
pub struct CsrGrid {
    cell: f32,
    boxes: Vec<Obb>,
    start: Vec<u32>,
    items: Vec<u32>,
}

impl CsrGrid {
    /// Builds the grid over `boxes` with square cells of `cell` metres.
    #[must_use]
    pub fn build(boxes: &[Obb], cell: f32) -> Self {
        let grid = Self {
            cell,
            boxes: boxes.to_vec(),
            start: Vec::new(),
            items: Vec::new(),
        };
        let cells = (NX * NX) as usize;
        let mut start = vec![0u32; cells + 1];
        for obb in boxes {
            for c in grid.cells_of(obb.centre, obb.radius()) {
                start[c + 1] += 1;
            }
        }
        for i in 1..=cells {
            start[i] += start[i - 1];
        }
        let mut fill = start[..cells].to_vec();
        let mut items = vec![0u32; start[cells] as usize];
        for (i, obb) in boxes.iter().enumerate() {
            for c in grid.cells_of(obb.centre, obb.radius()) {
                items[fill[c] as usize] = i as u32;
                fill[c] += 1;
            }
        }
        Self {
            start,
            items,
            ..grid
        }
    }

    /// Flat cell indices of the window of `radius` around `centre`, clamped to the domain.
    fn cells_of(&self, centre: Vec2, radius: f32) -> impl Iterator<Item = usize> {
        let (x0, x1, y0, y1) = self.window(centre, radius);
        (x0..=x1).flat_map(move |x| (y0..=y1).map(move |y| (x * NX + y) as usize))
    }

    /// Inclusive cell ranges `(x0, x1, y0, y1)` of the window, clamped; empty if `x0 > x1`.
    fn window(&self, centre: Vec2, radius: f32) -> (i32, i32, i32, i32) {
        let lo = self.index(centre - Vec2::splat(radius));
        let hi = self.index(centre + Vec2::splat(radius));
        (lo.0.max(0), hi.0.min(NX - 1), lo.1.max(0), hi.1.min(NX - 1))
    }

    fn index(&self, p: Vec2) -> (i32, i32) {
        (
            (p.x / self.cell).floor() as i32 + ORIGIN_CELL,
            (p.y / self.cell).floor() as i32 + ORIGIN_CELL,
        )
    }
}

impl QueryGrid for CsrGrid {
    fn query_into(&self, centre: Vec2, radius: f32, out: &mut Vec<Obb>) {
        let (x0, x1, y0, y1) = self.window(centre, radius);
        for x in x0..=x1 {
            for y in y0..=y1 {
                let c = (x * NX + y) as usize;
                let range = self.start[c] as usize..self.start[c + 1] as usize;
                out.extend(self.items[range].iter().map(|&i| self.boxes[i as usize]));
            }
        }
    }
}
