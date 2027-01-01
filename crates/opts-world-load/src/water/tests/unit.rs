//! Unit tests of `opts-world-load/src/water.rs`.

use opts_core::formats::map::MapWater;

#[test]
fn the_level_blends_between_the_corners_of_a_tile() {
    let w = MapWater {
        version: 1,
        levels: [0.0, 4.0, 0.0, 4.0],
    };
    // A quarter of the way east and anywhere north-south.
    assert!((w.level_at(0.25, 0.7) - 1.0).abs() < 1e-5);
}
