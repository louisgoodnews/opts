//! Lane kinds of a spline profile: road, bike, pedestrian, rail and aircraft paths.

use super::*;

pub use opts_types::{lane_kind, LaneKind, BIKE_LANE_MAX_WIDTH_M};

impl SplinePath {
    /// Kind of lane; `profile_name` is the `.sli` file name (any case).
    #[must_use]
    pub fn kind(&self, profile_name: &str) -> LaneKind {
        lane_kind(self.path_type, self.width, profile_name)
    }
}

impl SplineProfile {
    /// Lanes of the profile with their kind; `name` is the `.sli` file name.
    #[must_use]
    pub fn lane_kinds(&self, name: &str) -> Vec<(LaneKind, &SplinePath)> {
        self.paths.iter().map(|p| (p.kind(name), p)).collect()
    }

    /// Distinct lane kinds of the profile, in a fixed order. More than one kind means the spline
    /// is a *composite* (a street with a bike lane and a footpath, a tram street, ...): each kind
    /// is a sub-spline with its own traffic.
    #[must_use]
    pub fn composition(&self, name: &str) -> Vec<LaneKind> {
        let mut out: Vec<LaneKind> = Vec::new();
        for (k, _) in self.lane_kinds(name) {
            if !out.contains(&k) {
                out.push(k);
            }
        }
        out.sort_by_key(|k| *k as u8);
        out
    }

    /// Whether the profile carries bike lanes.
    #[must_use]
    pub fn has_bike_lane(&self, name: &str) -> bool {
        self.lane_kinds(name)
            .iter()
            .any(|(k, _)| *k == LaneKind::Bike)
    }
}
