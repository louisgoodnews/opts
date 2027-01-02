//! Height profile of a road piece: how far the centre line rises after `s` metres of a spline.
//!
//! Pure geometry on plain numbers, so the legacy readers (`opts-omsi-map`) and the AI lane graph
//! (`opts-traffic-lanes`) share one rule without either depending on the other's file format
//! (`docs/src/formats/map/tiles.md`, ADR-0014).

#[cfg(test)]
#[path = "height/tests/unit.rs"]
mod tests;

/// Height above the start of a spline's height profile after `s` of `length` metres.
///
/// With an explicit total height change `rise` (`[spline_h]` parameter 13) the profile is a cubic
/// Hermite ramp between the end gradients; otherwise the gradient changes linearly from start to
/// end (`rise = length · (g0 + g1) / 2`). The road mesh, footpaths and AI lanes share this rule
/// (`docs/src/formats/map/tiles.md`). `s` is clamped to `[0, length]`; a `length` below one
/// micrometre is treated as one micrometre.
#[must_use]
pub fn spline_height_offset(
    gradient_start: f64,
    gradient_end: f64,
    rise: Option<f64>,
    s: f64,
    length: f64,
) -> f64 {
    let length = length.max(1e-6);
    let s = s.max(0.0).min(length);
    match rise {
        Some(h) => {
            let t = s / length;
            let (m0, m1) = (gradient_start * length, gradient_end * length);
            let (t2, t3) = (t * t, t * t * t);
            (t3 - 2.0 * t2 + t) * m0 + (-2.0 * t3 + 3.0 * t2) * h + (t3 - t2) * m1
        }
        None => gradient_start * s + (gradient_end - gradient_start) * s * s / (2.0 * length),
    }
}
