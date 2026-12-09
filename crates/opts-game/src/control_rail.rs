//! Control protocol of the rail network: `rail.switch` reads the next points (distance, the ways
//! open, the way chosen) and, with `way`, chooses the way (the same as the `rail_branch_*`
//! actions). M-0113. `rail.trains` lists the AI rail vehicles on the network.

use bevy::prelude::*;
use opts_bevy::control::state::{ControlRegistry, Outcome};
use opts_bevy::PlayerVehicle;
use opts_cli::protocol::{code, RpcError};
use serde_json::{json, Value};

use crate::in_game::omsi_world::{
    points_ahead, way_by_id, way_id, AiTrain, RailNetwork, RailPlayer,
};

/// How far ahead the points are looked for (m), as the `rail_switch_toggle` action does.
const REACH_M: f32 = 150.0;

/// Registers `rail.switch` and `rail.trains`.
pub fn register(registry: &mut ControlRegistry) {
    registry.register("rail.switch", switch);
    registry.register("rail.trains", trains);
}

/// Every AI rail vehicle on the network (unscheduled and timetabled): its lane, distance along it,
/// direction, speed, the lanes still ahead of it and whether it drives a timetable run. The
/// cyclists of the bike pool share the component and are left out.
fn trains(world: &mut World, _params: &Value) -> Outcome {
    let mut q = world.query::<&AiTrain>();
    let list: Vec<Value> = q
        .iter(world)
        .map(|t| t.info())
        .filter(|i| !i.bike)
        .map(|i| {
            json!({
                "lane": i.lane,
                "s": i.s,
                "dir": i.dir,
                "speed": i.speed,
                "scheduled": i.scheduled,
                "route": i.route,
            })
        })
        .collect();
    Outcome::ok(json!({ "count": list.len(), "trains": list }))
}

fn switch(world: &mut World, params: &Value) -> Outcome {
    (|| {
        let want = match params.get("way").and_then(Value::as_str) {
            Some(w) => Some(
                way_by_id(w)
                    .ok_or_else(|| RpcError::invalid_params("`way` is straight, left or right"))?,
            ),
            None => None,
        };
        world.resource_scope(|world: &mut World, net: Mut<RailNetwork>| {
            let mut q = world.query_filtered::<&mut RailPlayer, With<PlayerVehicle>>();
            let Some(mut player) = q.iter_mut(world).next() else {
                return Err(RpcError::new(
                    code::NOT_READY,
                    "the player has no rail vehicle",
                ));
            };
            let Some(train) = player.train_mut() else {
                return Ok(json!({ "placed": false, "ahead": null }));
            };
            if let Some(b) = want {
                train.branch = b;
            }
            let ahead = points_ahead(train, &net.0, REACH_M);
            // The points object ahead: its place and position, and the position the train needs.
            let object = train
                .next_switch(&net.0, REACH_M)
                .and_then(|a| net.0.lane(a.wanted)?.gate)
                .map(|g| {
                    let (x, y) = opts_sim::pedestrian::switches::switch_place(g.switch);
                    json!({
                        "x": x,
                        "y": y,
                        "position": net.0.switch_position(g.switch),
                        "needed": g.position,
                    })
                });
            Ok(json!({
                "placed": true,
                "points_objects": net.0.switches().count(),
                "points": net.0.switches().take(50).map(|k| {
                    let (x, y) = opts_sim::pedestrian::switches::switch_place(k);
                    json!({ "x": x, "y": y, "position": net.0.switch_position(k), "lanes": net.0.switch_lanes(k).len() })
                }).collect::<Vec<_>>(),
                "object": object,
                "ahead": ahead.map(|a| json!({
                    "distance_m": a.distance_m,
                    "ways": a.ways.iter().map(|b| way_id(*b)).collect::<Vec<_>>(),
                    "chosen": way_id(a.chosen),
                })),
            }))
        })
    })()
    .into()
}
