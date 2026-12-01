//! The scheduled AI bus of the maps: a dot in the route colour with the heading arrow inside it.

use bevy::math::Vec2;

use super::shapes::{arrow, fill_disc, fill_triangle};
use super::{Canvas, MapColors};

/// Radius of the dot at one unit (176 px is one unit, the mini map).
const DOT_RADIUS: f32 = 4.5;
/// Arrow length as a share of the dot radius: the arrow stays inside the dot.
const ARROW_SHARE: f32 = 0.7;

/// Draws one scheduled bus at `c` (canvas pixels) with `screen_heading` (rad, clockwise from up).
/// The ground-coloured halo separates the dot from the roads under it.
pub(super) fn draw_bus(
    canvas: &mut Canvas,
    c: Vec2,
    screen_heading: f32,
    unit: f32,
    colors: &MapColors,
) {
    let r = DOT_RADIUS * unit.max(0.75);
    fill_disc(canvas, c, r + 1.5 * unit, colors.ground);
    fill_disc(canvas, c, r, colors.route);
    let t = arrow(c, screen_heading, r * ARROW_SHARE);
    fill_triangle(canvas, t, colors.ground, 0.0);
}
