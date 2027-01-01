//! Unit tests of `opts-omsi-map/src/formats/map/water.rs`.

use super::*;

#[test]
fn corners_blend_bilinearly() {
    let w = MapWater {
        version: 1,
        levels: [0.0, 10.0, 20.0, 30.0],
    };
    assert_eq!(w.level_at(0.0, 0.0), 0.0);
    assert_eq!(w.level_at(1.0, 0.0), 10.0);
    assert_eq!(w.level_at(0.0, 1.0), 20.0);
    assert_eq!(w.level_at(1.0, 1.0), 30.0);
    assert_eq!(w.level_at(0.5, 0.5), 15.0);
    assert!(!w.is_flat());
    assert!(MapWater {
        version: 1,
        levels: [-5.0; 4]
    }
    .is_flat());
}

#[test]
fn test_parse_water() {
    let mut data = Vec::with_capacity(20);
    data.extend_from_slice(&1u32.to_le_bytes());
    data.extend_from_slice(&(-5.0f32).to_le_bytes());
    data.extend_from_slice(&(-5.0f32).to_le_bytes());
    data.extend_from_slice(&(-5.0f32).to_le_bytes());
    data.extend_from_slice(&(-5.0f32).to_le_bytes());

    let water = MapWater::parse(&data).unwrap();
    assert_eq!(water.version, 1);
    assert_eq!(water.levels, [-5.0, -5.0, -5.0, -5.0]);
}
