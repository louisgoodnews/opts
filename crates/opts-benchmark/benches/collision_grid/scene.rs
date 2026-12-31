//! The synthetic scene of the collision grid bench: boxes and query points from a fixed seed.

use glam::Vec2;
use opts_collision::Obb;

/// Side of the box-centre square, metres.
const DOMAIN_M: f32 = 1_000.0;
/// Fixed seed for boxes and query points.
const SEED: u64 = 0x0239_0173;

/// SplitMix64: a small fixed-seed generator, so the bench needs no extra dependency.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `[lo, hi)`.
    fn range(&mut self, lo: f32, hi: f32) -> f32 {
        let unit = (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32;
        lo + (hi - lo) * unit
    }
}

/// The scene: `count` static boxes, the first `k` of them are the first `k` of the same sequence.
pub fn boxes(count: usize) -> Vec<Obb> {
    let mut rng = Rng(SEED);
    (0..count)
        .map(|_| {
            let centre = Vec2::new(rng.range(0.0, DOMAIN_M), rng.range(0.0, DOMAIN_M));
            let half = Vec2::new(rng.range(1.0, 4.0), rng.range(1.0, 4.0));
            let heading = rng.range(0.0, std::f32::consts::TAU);
            Obb::new(centre, half, heading, 0.0, 1.5)
        })
        .collect()
}

/// The query points: uniform in a square that is larger than the box domain.
pub fn points(count: usize) -> Vec<Vec2> {
    let mut rng = Rng(SEED ^ 0x51);
    (0..count)
        .map(|_| {
            Vec2::new(
                rng.range(-50.0, DOMAIN_M + 50.0),
                rng.range(-50.0, DOMAIN_M + 50.0),
            )
        })
        .collect()
}
