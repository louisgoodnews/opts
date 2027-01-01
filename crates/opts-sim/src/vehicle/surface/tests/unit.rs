//! Unit tests of `opts-sim/src/vehicle/surface.rs`.

use super::*;

#[test]
fn a_wash_clears_the_dirt_and_remembers_its_time() {
    let mut s = VehicleSurface {
        dirt: 0.8,
        ..VehicleSurface::default()
    };
    assert_eq!(s.wiped_at, None);
    s.wash(1234.0);
    assert_eq!(s.dirt, 0.0);
    assert_eq!(s.wiped_at, Some(1234.0));
}
