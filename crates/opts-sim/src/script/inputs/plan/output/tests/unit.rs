//! Unit tests of `opts-sim/src/script/inputs/plan/output.rs`.

use super::*;

#[test]
fn dirt_norm_is_consumed_by_the_weather_overlays() {
    assert_eq!(
        output_row("Dirt_Norm").map(|r| r.consumer),
        Some(Consumer::Overlay)
    );
    assert_eq!(
        output_row("dirt_norm").map(|r| r.consumer),
        Some(Consumer::Overlay)
    );
}
