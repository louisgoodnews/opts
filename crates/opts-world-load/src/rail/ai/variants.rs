//! Reads the AI lists once: every rail vehicle with its coupling chain.

use super::*;
use std::collections::HashSet;
use std::sync::Arc;

type TrackSet = Option<Arc<HashSet<u64>>>;

/// Reads the AI lists once and keeps every rail vehicle (`[type] 2`) with its coupling chain.
pub fn load_rail_variants(
    job: Option<ResMut<WorldLoadJob>>,
    mut pool: ResMut<RailAiPool>,
    mut bikes: ResMut<BikeAiPool>,
) {
    let Some(mut job) = job else { return };
    if pool.started {
        return;
    }
    pool.started = true;
    pool.rng = 0x7A41_C0DE;
    bikes.0.started = true;
    bikes.0.rng = 0xB1CE_0001;
    // The lists in force on the map date (Chrono group updates merged in).
    let Some(bytes) = job.data_bytes("ailists.cfg") else {
        return;
    };
    let lists = opts_core::formats::map::AiLists::parse(&bytes);
    register_group_vehicles(&mut pool, &lists);
    // The track elements each group runs on, from its scheduled trips (OPTS-153).
    let tracks = job
        .timetables()
        .map(|tt| group_tracks(&tt))
        .unwrap_or_default();
    let mut seen = HashSet::new();
    // (named by the map, track set, spec)
    let mut trains: Vec<(bool, TrackSet, TrainSpec)> = Vec::new();
    for (own, vehicle, group) in candidates(&lists) {
        let f = vehicle.to_ascii_lowercase();
        let zug = f.ends_with(".zug");
        if !(zug || f.ends_with(".bus") || f.ends_with(".ovh")) || !seen.insert(f.clone()) {
            continue;
        }
        let loaded = if zug {
            load_zug_spec(&job, vehicle)
        } else {
            load_spec(&job, vehicle)
        };
        let Some((spec, light)) = loaded else {
            continue;
        };
        if light {
            bikes.0.specs.push(spec);
        } else {
            pool.rail_files.insert(vehicle.to_ascii_lowercase());
            let set = tracks.get(&group.to_ascii_lowercase()).cloned();
            trains.push((own, set, spec));
        }
    }
    let trains = name_fleet(job.map_folder_name(), trains);
    store_trains(&mut pool, trains);
    tracing::info!(
        trains = pool.specs.len(),
        restricted = pool.track_ids.iter().filter(|t| t.is_some()).count(),
        riders = bikes.0.specs.len(),
        "rail vehicles and cycles in the AI lists"
    );
}

/// Puts each group's vehicle names into the pool, keyed by the lower-case group name.
fn register_group_vehicles(pool: &mut RailAiPool, lists: &opts_core::formats::map::AiLists) {
    for g in &lists.groups {
        pool.group_vehicles.insert(
            g.name.to_ascii_lowercase(),
            g.entries.iter().map(|e| e.vehicle.clone()).collect(),
        );
    }
    for d in &lists.depot_groups {
        pool.group_vehicles
            .insert(d.name.to_ascii_lowercase(), d.vehicles.clone());
    }
}

/// Every vehicle of the lists with its group and whether the map names that group as its own.
///
/// A map names its own fleet: the depot vehicles (EVAG's NF6D on the tram map), groups called
/// after trams, and groups whose timetable trips run on this map's tracks. The rest of the
/// lists (U-Bahn cars, regional trains) are traffic of other networks; they are used only when
/// the map names no fleet of its own.
fn candidates(lists: &opts_core::formats::map::AiLists) -> Vec<(bool, &str, &str)> {
    let tram_groups = |name: &str| {
        let n = name.to_ascii_lowercase();
        ["tram", "strassenbahn", "variobahn", "stadtbahn"]
            .iter()
            .any(|k| n.contains(k))
    };
    let mut out: Vec<(bool, &str, &str)> = Vec::new();
    for d in &lists.depot_groups {
        out.extend(
            d.vehicles
                .iter()
                .map(|v| (true, v.as_str(), d.name.as_str())),
        );
    }
    for g in &lists.groups {
        let own = tram_groups(&g.name);
        out.extend(
            g.entries
                .iter()
                .map(|e| (own, e.vehicle.as_str(), g.name.as_str())),
        );
    }
    out
}

/// Marks the map's own fleet (`own`, as before OPTS-153). Decision 0061 (owner, narrowed): only
/// Wuppertal2 gets the new rule, where a group with scheduled track data also counts as the map's
/// fleet. Every other map keeps the parent's marks, so its spawned set does not change. The gate is
/// the map folder name, an explicit scope rather than a data rule; a data rule that selects
/// Wuppertal2 alone was not found (five other maps have an own fleet with track data).
fn name_fleet(
    map: &str,
    trains: Vec<(bool, TrackSet, TrainSpec)>,
) -> Vec<(bool, TrackSet, TrainSpec)> {
    let fleet_tracked = map.eq_ignore_ascii_case("Wuppertal2")
        && trains.iter().any(|(own, set, _)| *own && set.is_some());
    trains
        .into_iter()
        .map(|(own, set, spec)| {
            let named = own || (fleet_tracked && set.is_some());
            (named, set, spec)
        })
        .collect()
}

/// Keeps the named fleet when the map names one, and stores the specs with their track sets.
fn store_trains(pool: &mut RailAiPool, trains: Vec<(bool, TrackSet, TrainSpec)>) {
    // Depot buses are road vehicles: only a rail fleet of the map's own counts as "named".
    let any_named = trains.iter().any(|(named, _, _)| *named);
    let kept: Vec<(TrackSet, TrainSpec)> = trains
        .into_iter()
        .filter(|(named, _, _)| *named || !any_named)
        .map(|(_, set, spec)| (set, spec))
        .collect();
    pool.track_ids = kept.iter().map(|(set, _)| set.clone()).collect();
    pool.specs = kept.into_iter().map(|(_, spec)| spec).collect();
}
