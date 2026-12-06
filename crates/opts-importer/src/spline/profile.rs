//! The parts of a spline profile: height strips, ribbon profiles, paths and rail geometry, copied
//! field by field from the parser's `.sli` types.

use opts_model::{
    SplineGraphicalProfileRecord, SplineHeightProfileRecord, SplinePathRecord,
    SplineProfilePointRecord, SplineRailEnhRecord,
};
use opts_omsi::formats::scenery::{
    SplineGraphicalProfile, SplineHeightProfile, SplinePath, SplineProfilePoint, SplineRailEnh,
};

/// A terrain height strip.
pub(super) fn height(h: &SplineHeightProfile) -> SplineHeightProfileRecord {
    SplineHeightProfileRecord {
        x_start: h.x_start,
        x_end: h.x_end,
        z_start: h.z_start,
        z_end: h.z_end,
    }
}

/// A ribbon profile with its points.
pub(super) fn graphical(g: &SplineGraphicalProfile) -> SplineGraphicalProfileRecord {
    SplineGraphicalProfileRecord {
        texture_index: g.texture_index,
        points: g.points.iter().map(point).collect(),
    }
}

/// One profile point.
fn point(p: &SplineProfilePoint) -> SplineProfilePointRecord {
    SplineProfilePointRecord {
        x: p.x,
        z: p.z,
        u: p.u,
        v_slope: p.v_slope,
    }
}

/// A traffic, pedestrian or rail lane.
pub(super) fn path(p: &SplinePath) -> SplinePathRecord {
    SplinePathRecord {
        path_type: p.path_type,
        offset_x: p.offset_x,
        offset_z: p.offset_z,
        width: p.width,
        direction: p.direction,
        extra: p.extra,
    }
}

/// The rail geometry parameters.
pub(super) fn rail(r: &SplineRailEnh) -> SplineRailEnhRecord {
    SplineRailEnhRecord {
        rail_length: r.rail_length,
        joints: r.joints,
        wavelength: r.wavelength,
        amplitude: r.amplitude,
        power: r.power,
        wavelength_z: r.wavelength_z,
        amplitude_z: r.amplitude_z,
        power_z: r.power_z,
    }
}
