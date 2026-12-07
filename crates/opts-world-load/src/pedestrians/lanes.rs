//! The footpath lanes of a tile and their registration with the pedestrian network.

use super::*;
use crate::tile_parts::TileParts;
use opts_importer::scenery::parsed_path;

/// The footpath lanes of one tile, and the lanes of its signal-controlled crossings with the
/// light each one is governed by (`(object id_code, traffic_light_index)`, as the traffic signals
/// are keyed).
#[derive(Default)]
pub(crate) struct TileFootpaths {
    pub(crate) lanes: Vec<FootLane>,
    pub(crate) crossings: Vec<(SignalKey, FootLane)>,
}

/// Footpath lanes of a tile in the world frame: splines (`profile.paths`) and the paths of the
/// placed scenery objects.
pub(crate) fn tile_lanes(
    job: &mut WorldLoadJob,
    tile: &TileParts,
    attached: &[(MapObjectRecord, f32)],
    terrain: Option<&TileTerrain>,
    origin: (f32, f32),
) -> TileFootpaths {
    let mut out = TileFootpaths::default();
    for inst in &tile.elements.splines {
        let Some(profile) = job.sli(&inst.sli_file) else {
            continue;
        };
        if profile.paths.iter().any(|p| p.path_type == 1) {
            let rec = opts_importer::map_spline::spline_instance_from(inst);
            let prof = opts_importer::spline::spline_from_profile(&profile);
            out.lanes.extend(lanes_from_spline(&rec, &prof, origin));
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
        if !sco.paths.iter().any(|p| p.path_type == 1) {
            continue;
        }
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
        // One path at a time, so that each lane knows the `[path]` it came from.
        for path in sco.paths.iter().map(parsed_path) {
            for lane in lanes_from_object(std::slice::from_ref(&path), world, obj.heading_deg) {
                if let Some(index) = path.traffic_light_index {
                    out.crossings.push(((obj.id_code, index), lane.clone()));
                }
                out.lanes.push(lane);
            }
        }
    }
    out
}

/// Registers a tile's lanes with the network, and its crossings with the crossing gates.
pub(crate) fn register_tile(commands: &mut Commands, key: (i32, i32), foot: TileFootpaths) {
    commands.queue(move |world: &mut World| {
        if let Some(mut net) = world.get_resource_mut::<PedestrianNetwork>() {
            net.0.insert_tile(key, foot.lanes);
        }
        if let Some(mut crossings) = world.get_resource_mut::<PedestrianCrossings>() {
            crossings.insert_tile(key, foot.crossings);
        }
    });
}

/// Removes an unloaded tile's lanes and crossings.
pub(crate) fn unregister_tile(commands: &mut Commands, key: (i32, i32)) {
    commands.queue(move |world: &mut World| {
        if let Some(mut net) = world.get_resource_mut::<PedestrianNetwork>() {
            net.0.remove_tile(key);
        }
        if let Some(mut crossings) = world.get_resource_mut::<PedestrianCrossings>() {
            crossings.remove_tile(key);
        }
    });
}
