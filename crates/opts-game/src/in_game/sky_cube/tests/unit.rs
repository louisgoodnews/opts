//! Unit tests of `opts-game/src/in_game/sky_cube.rs`.

use super::*;

#[test]
fn rows_average_in_linear_light() {
    // Two pixels: black and white; the mean of sRGB 0 and 255 is linear 0.5, not 0.21.
    let data = [0, 0, 0, 255, 255, 255, 255, 255];
    let c = row_colour(&data, 2, 0).unwrap();
    assert!((c[0] - 0.5).abs() < 1e-5 && (c[2] - 0.5).abs() < 1e-5);
    assert!(row_colour(&data, 2, 1).is_none(), "past the end");
    assert!(row_colour(&data, 0, 0).is_none());
}
