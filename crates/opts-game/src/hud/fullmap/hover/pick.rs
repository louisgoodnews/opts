//! The hit test of the full-size map's hover: the scheduled bus under the cursor.

use bevy::math::{DVec2, Vec2};
use opts_world_load::traffic::ScheduledBus;

use crate::hud::fullmap::viewport::Viewport;

/// How far from a bus's dot the cursor still picks it (logical px).
pub const PICK_RADIUS_PX: f32 = 12.0;

/// The index of the scheduled bus nearest to `cursor` (logical px on a `screen`) within
/// [`PICK_RADIUS_PX`], or `None` when no bus is that close.
#[must_use]
pub fn nearest_bus(
    buses: &[ScheduledBus],
    viewport: &Viewport,
    screen: Vec2,
    cursor: Vec2,
) -> Option<usize> {
    buses
        .iter()
        .enumerate()
        .filter_map(|(i, bus)| {
            let dot = viewport.world_to_screen(DVec2::from(bus.position), screen);
            let d = dot.distance(cursor);
            (d <= PICK_RADIUS_PX).then_some((i, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}
