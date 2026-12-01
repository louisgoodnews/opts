//! The scheduled AI buses on the full-size map: a dot with the heading arrow inside it for each
//! bus in view, and the bus positions the redraw watches for motion.

use super::super::*;
use crate::hud::route_path::ScheduledVehicles;

/// The scheduled buses inside the view, in metres from the centre: (position, heading). The view is
/// the square the canvas shows (half its side is `radius_m`); a bus outside it is not drawn.
pub(super) fn bus_pixels(
    scheduled: &ScheduledVehicles,
    centre: DVec2,
    radius_m: f64,
) -> Vec<(Vec2, f32)> {
    scheduled
        .buses
        .iter()
        .filter_map(|b| {
            let d = DVec2::from(b.position) - centre;
            let in_view = d.x.abs() <= radius_m && d.y.abs() <= radius_m;
            in_view.then(|| (Vec2::new(d.x as f32, d.y as f32), b.heading as f32))
        })
        .collect()
}

/// The markers followed by every scheduled bus (not culled: the redraw follows the motion of the
/// buses that are on the road), as the redraw compares them from one frame to the next.
pub(super) fn with_buses(
    markers: &[(DVec2, f32, bool)],
    scheduled: &ScheduledVehicles,
) -> Vec<(DVec2, f32, bool)> {
    let mut all = markers.to_vec();
    all.extend(
        scheduled
            .buses
            .iter()
            .map(|b| (DVec2::from(b.position), b.heading as f32, false)),
    );
    all
}
