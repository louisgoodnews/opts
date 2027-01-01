//! Which track a rail AI vehicle may use (OPTS-153): the track elements that the scheduled trips
//! of its vehicle group run on. A group without scheduled track data keeps no restriction.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use opts_core::formats::timetable::Timetables;

/// The track element identifiers (spline or object ID codes) of each vehicle group, by lower-case
/// group name. A group appears only when one of its trips has a `.ttr` track on this map.
#[must_use]
pub fn group_tracks(tt: &Timetables) -> HashMap<String, Arc<HashSet<u64>>> {
    let mut out: HashMap<String, HashSet<u64>> = HashMap::new();
    for (_, line) in &tt.lines {
        for tour in &line.tours {
            let group = tour.vehicle_group.to_ascii_lowercase();
            for run in &tour.trips {
                let Some(trip) = tt.trip(&run.trip) else {
                    continue;
                };
                let Some(entries) = tt.track(&trip.name) else {
                    continue;
                };
                out.entry(group.clone())
                    .or_default()
                    .extend(entries.iter().map(|e| u64::from(e.id)));
            }
        }
    }
    out.into_iter().map(|(g, set)| (g, Arc::new(set))).collect()
}

/// The indices (below `count`) of the specs that may take a lane built from element `source`:
/// every spec without a track set, and each spec whose set holds `source`.
#[must_use]
pub fn fitting_specs(
    track_ids: &[Option<Arc<HashSet<u64>>>],
    count: usize,
    source: u64,
) -> Vec<usize> {
    (0..count)
        .filter(|&i| {
            track_ids
                .get(i)
                .and_then(Option::as_ref)
                .is_none_or(|set| set.contains(&source))
        })
        .collect()
}

#[cfg(test)]
#[path = "tracks/tests/unit.rs"]
mod tests;
