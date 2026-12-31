//! A bench-local copy of `opts_collision::ColliderGrid` whose `HashMap` uses a cheap
//! multiply-rotate hasher (FxHash style) instead of the default SipHash. The copy exists only to
//! measure how much of the gap to CSR is the hasher; the product grid is not changed.

use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

use glam::Vec2;
use opts_collision::Obb;

use super::QueryGrid;

/// The FxHash multiplier (64-bit).
const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

/// A multiply-rotate hasher for the two `i32` words of a cell key.
#[derive(Default)]
pub struct FxHasher {
    hash: u64,
}

impl FxHasher {
    fn add(&mut self, word: u64) {
        self.hash = (self.hash.rotate_left(5) ^ word).wrapping_mul(SEED);
    }
}

impl Hasher for FxHasher {
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.add(u64::from(b));
        }
    }

    fn write_i32(&mut self, i: i32) {
        self.add(u64::from(i as u32));
    }

    fn finish(&self) -> u64 {
        self.hash
    }
}

/// Static boxes in a `HashMap` grid keyed by cell, hashed with `FxHasher`.
pub struct FxGrid {
    cell: f32,
    cells: HashMap<(i32, i32), Vec<Obb>, BuildHasherDefault<FxHasher>>,
}

impl FxGrid {
    /// A grid with square cells of `cell` metres.
    #[must_use]
    pub fn new(cell: f32) -> Self {
        Self {
            cell,
            cells: HashMap::default(),
        }
    }

    fn index(&self, p: Vec2) -> (i32, i32) {
        (
            (p.x / self.cell).floor() as i32,
            (p.y / self.cell).floor() as i32,
        )
    }

    /// Adds a box to every cell its bounding circle touches (as `ColliderGrid::insert`).
    pub fn insert(&mut self, obb: Obb) {
        let r = obb.radius();
        let (lo, hi) = (
            self.index(obb.centre - Vec2::splat(r)),
            self.index(obb.centre + Vec2::splat(r)),
        );
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                self.cells.entry((x, y)).or_default().push(obb);
            }
        }
    }
}

impl QueryGrid for FxGrid {
    fn query_into(&self, centre: Vec2, radius: f32, out: &mut Vec<Obb>) {
        let (lo, hi) = (
            self.index(centre - Vec2::splat(radius)),
            self.index(centre + Vec2::splat(radius)),
        );
        for x in lo.0..=hi.0 {
            for y in lo.1..=hi.1 {
                if let Some(v) = self.cells.get(&(x, y)) {
                    out.extend_from_slice(v);
                }
            }
        }
    }
}
