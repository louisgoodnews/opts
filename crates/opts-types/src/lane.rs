//! What a spline path lane is for: road, bike, pedestrian, rail or aircraft. A pure value rule
//! shared by the legacy `.sli` reader (`opts-omsi-scenery`) and the native spline record
//! (`opts-model`), so both classify a `[path]` the same way (M-0177 S7c2a0).

/// What a path lane is for, beyond OMSI's four `[path]` types (`docs/src/simulation/lane-kinds.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum LaneKind {
    /// Lane for cars, buses and trucks.
    Road,
    /// Lane for cyclists: a road-type path that is too narrow for a motor vehicle, or any
    /// pedestrian/road path of a profile whose file name says bike.
    Bike,
    /// Footpath.
    Pedestrian,
    /// Track (trams, trains).
    Rail,
    /// Aircraft path.
    Aircraft,
}

/// Widest road-type path (m) still read as a bike lane. The corpus has 59 road paths of width
/// 0.1 (e.g. `Invis_Human_Fahrrad.sli`, whose two ±0.85 m lanes are the bike lanes of a
/// footpath), 45 at 0.5; the 1,118 at 1.0 are bus-only guideways (`ÖPNV_BOT.sli`) and stay
/// road lanes ❓ (inferred, not documented by OMSI).
pub const BIKE_LANE_MAX_WIDTH_M: f32 = 0.6;

/// File-name fragments that mark a profile as a bike facility.
const BIKE_NAME_HINTS: [&str; 4] = ["fahrrad", "bike", "radweg", "cycle"];

/// The kind of one `[path]` (`path_type` 0 to 2, other values aircraft), given its width and the
/// `.sli` file name (any case) that feeds the bike heuristic.
#[must_use]
pub fn lane_kind(path_type: u32, width: f32, profile_name: &str) -> LaneKind {
    let name = profile_name.to_lowercase();
    let named_bike = BIKE_NAME_HINTS.iter().any(|h| name.contains(h));
    match path_type {
        0 if width <= BIKE_LANE_MAX_WIDTH_M || (named_bike && width < 1.5) => LaneKind::Bike,
        0 => LaneKind::Road,
        1 => LaneKind::Pedestrian,
        2 => LaneKind::Rail,
        _ => LaneKind::Aircraft,
    }
}
