//! The lane walk of the phantom scan: which samples of a lane lie in an obstacle's footprint (M-0185).
//!
//! Samples are skipped in blocks: a block whose first sample is too far from the footprint cannot
//! hold a sample inside it, because `point_at` moves at most one metre per metre of arc.

use glam::DVec2;

use super::{Obstacle, AI_HALF_WIDTH_M, STEP_M};
use crate::geometry::PathGeometry;

/// Samples per block of the footprint scan.
const BLOCK: usize = 32;

/// Arc-length samples of a lane of `length` metres, accumulated in steps of `STEP_M` as the phantom
/// scan always did, so every value is bit-identical to the former walk.
pub(super) fn arc_samples(length: f64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut s = 0.0;
    while s <= length + 1e-9 {
        out.push(s);
        s += STEP_M;
    }
    out
}

/// The smallest and largest sample at which the lane's centre line is inside the footprint of `o`
/// (`axis` and `right` are its frame); `(inf, -inf)` when it never is.
pub(super) fn footprint_span(
    g: &PathGeometry,
    samples: &[f64],
    o: &Obstacle,
    axis: DVec2,
    right: DVec2,
) -> (f64, f64) {
    // A point inside the footprint is within this distance of its centre. A sample lies at most
    // (BLOCK - 1) * STEP_M metres of arc from its block's first sample, so the margin covers it.
    let reach =
        (o.length * 0.5).hypot(o.width * 0.5 + AI_HALF_WIDTH_M) + BLOCK as f64 * STEP_M + 1.0;
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for block in samples.chunks(BLOCK) {
        if (g.point_at(block[0]) - o.centre).length() > reach {
            continue;
        }
        for &s in block {
            let r = g.point_at(s) - o.centre;
            if r.dot(axis).abs() <= o.length * 0.5
                && r.dot(right).abs() <= o.width * 0.5 + AI_HALF_WIDTH_M
            {
                lo = lo.min(s);
                hi = hi.max(s);
            }
        }
    }
    (lo, hi)
}
