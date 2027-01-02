//! Track and cycle-path lanes of a tile in the session frame and their registration with the networks.

use super::*;
use crate::tile_parts::TileParts;
use opts_importer::scenery::parsed_path;
use std::collections::HashMap;
use std::sync::Arc;

/// Track lanes of a tile in the session frame: splines (rail `[path]` of their profile) and the
/// rail paths of placed objects (points, crossings, junction plates).
pub(crate) fn tile_rail_lanes(
    job: &mut WorldLoadJob,
    tile: &TileParts,
    attached: &[(MapObjectRecord, f32)],
    terrain: Option<&TileTerrain>,
    origin: (f32, f32),
) -> Vec<FootLane> {
    let mut out = Vec::new();
    for inst in &tile.elements.splines {
        let Some(profile) = job.sli(&inst.sli_file) else {
            continue;
        };
        if profile.paths.iter().any(|p| p.path_type == PATH_TYPE_RAIL) {
            let name = inst.sli_file.rsplit(['\\', '/']).next().unwrap_or("");
            record_source_name(&mut job.rail_source_names, inst.id_code, &inst.sli_file);
            let lanes = lanes_of_kind(inst, &profile, name, origin, LaneKind::Rail);
            out.extend(lanes.into_iter().map(|l| l.with_source(inst.id_code)));
        }
    }
    let placed = tile
        .elements
        .objects
        .iter()
        .map(|o| (o, None))
        .chain(attached.iter().map(|(o, z)| (o, Some(*z))));
    for (obj, attached_z) in placed {
        let Some((_, sco)) = job.sco(&obj.sco_file) else {
            continue;
        };
        if !sco.paths.iter().any(|p| p.path_type == PATH_TYPE_RAIL) {
            continue;
        }
        record_source_name(&mut job.rail_source_names, obj.id_code, &obj.sco_file);
        let absolute = sco.has_absolute_height();
        let ground = if absolute {
            0.0
        } else {
            terrain.map_or(0.0, |t| t.height(obj.position[0], obj.position[1]))
        };
        let z = match (attached_z, absolute) {
            (Some(z), true) => z,
            _ => ground + obj.position[2],
        };
        let world = Vec3::new(origin.0 + obj.position[0], origin.1 + obj.position[1], z);
        if sco.switch_positions > 0 {
            let key = opts_sim::pedestrian::switches::switch_key(world.x, world.y);
            let lanes = opts_sim::pedestrian::lanes_from_points_object(
                &sco.paths.iter().map(parsed_path).collect::<Vec<_>>(),
                world,
                obj.heading_deg,
                PATH_TYPE_RAIL,
                key,
            );
            out.extend(lanes.into_iter().map(|l| l.with_source(obj.id_code)));
            continue;
        }
        let lanes = lanes_from_object_of_type(
            &sco.paths.iter().map(parsed_path).collect::<Vec<_>>(),
            world,
            obj.heading_deg,
            PATH_TYPE_RAIL,
        );
        out.extend(lanes.into_iter().map(|l| l.with_source(obj.id_code)));
    }
    out
}

/// Records the map file (`.sli` profile or `.sco` object) a rail source id was built from. Called
/// once per element when its lanes are built; the first file recorded for an id is kept.
pub(crate) fn record_source_name(names: &mut HashMap<u64, Arc<str>>, id: u64, file: &str) {
    names.entry(id).or_insert_with(|| Arc::from(file));
}

/// The map file a rail source id was built from, if one was recorded (for the spawn log).
#[must_use]
pub(crate) fn source_name(names: &HashMap<u64, Arc<str>>, id: u64) -> Option<&str> {
    names.get(&id).map(|n| &**n)
}

#[cfg(test)]
#[path = "lanes/tests/unit.rs"]
mod tests;

/// Cycle-path lanes of a tile's splines in the session frame.
pub(crate) fn tile_bike_lanes(
    job: &mut WorldLoadJob,
    tile: &TileParts,
    origin: (f32, f32),
) -> Vec<FootLane> {
    let mut out = Vec::new();
    for inst in &tile.elements.splines {
        let Some(profile) = job.sli(&inst.sli_file) else {
            continue;
        };
        let name = inst.sli_file.rsplit(['\\', '/']).next().unwrap_or("");
        out.extend(lanes_of_kind(inst, &profile, name, origin, LaneKind::Bike));
    }
    out
}

/// Registers a tile's cycle-path lanes.
pub(crate) fn register_bike_tile(commands: &mut Commands, key: (i32, i32), lanes: Vec<FootLane>) {
    commands.queue(move |world: &mut World| {
        if let Some(mut net) = world.get_resource_mut::<BikeNetwork>() {
            net.0.insert_tile(key, lanes);
        }
    });
}

/// Removes an unloaded tile's cycle-path lanes.
pub(crate) fn unregister_bike_tile(commands: &mut Commands, key: (i32, i32)) {
    commands.queue(move |world: &mut World| {
        if let Some(mut net) = world.get_resource_mut::<BikeNetwork>() {
            net.0.remove_tile(key);
        }
    });
}

/// Registers a tile's track lanes.
pub(crate) fn register_tile(commands: &mut Commands, key: (i32, i32), lanes: Vec<FootLane>) {
    commands.queue(move |world: &mut World| {
        if let Some(mut net) = world.get_resource_mut::<RailNetwork>() {
            net.0.insert_tile(key, lanes);
        }
    });
}

/// Removes an unloaded tile's track lanes.
pub(crate) fn unregister_tile(commands: &mut Commands, key: (i32, i32)) {
    commands.queue(move |world: &mut World| {
        if let Some(mut net) = world.get_resource_mut::<RailNetwork>() {
            net.0.remove_tile(key);
        }
    });
}
