//! The rooms of the consists: whether the listener is inside the vehicle a voice belongs to (OPTS-304).
//!
//! A consist is a head and the units behind it (an articulated bus' trailers, a tram's cars). In the
//! walking and free views the listener is inside when it is in the body box of any unit of the
//! consist, so a trailer's interior counts as inside the vehicle. The cockpit and passenger views
//! stay inside and the external view stays outside.
//!
//! Why a voice of the head is heard when the listener is in the trailer: the `[viewpoint]` 2 and 6
//! sounds are the vehicle's interior sounds, and the trailer is part of the vehicle's interior, so
//! a passenger in the trailer hears the head's interior loops as anybody inside does. The head's
//! cab is not a room of its own in this rule. The units are collected once per update by
//! [`collect_rooms`]; a voice finds its consist with one map lookup on the unit it hangs on.

use std::collections::HashMap;

use bevy::prelude::*;
use opts_bevy::{AiVariables, ArticulatedChain, CameraState, MainCamera};

use super::listener::listener_in_consist;
use crate::in_game::omsi_world::VehicleComposition;
use crate::in_game::weather::behind;
use crate::sound_logic::foreign_view;

/// Whether the listener is inside each consist, and which consist each unit belongs to.
#[derive(Resource, Debug, Clone, Default)]
pub struct Rooms {
    /// The index into `inside` of the consist each unit belongs to.
    of_unit: HashMap<Entity, usize>,
    /// Whether the listener is inside each consist, in the order they were collected.
    inside: Vec<bool>,
}

impl Rooms {
    /// Whether the listener is inside the consist that `unit` belongs to; `None` when the unit is
    /// in no consist (a solo vehicle), so the caller decides by the unit's own box.
    #[must_use]
    pub fn inside(&self, unit: Entity) -> Option<bool> {
        self.of_unit
            .get(&unit)
            .and_then(|&index| self.inside.get(index).copied())
    }
}

/// The vehicles with an articulated chain or a rail consist, with each one's chain and consist.
type Consists<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        Option<&'static ArticulatedChain>,
        Option<&'static VehicleComposition>,
        Has<AiVariables>,
    ),
    Or<(With<ArticulatedChain>, With<VehicleComposition>)>,
>;

/// Collects every consist of the vehicles and whether the listener is inside it. Runs once per
/// update, before the voices are streamed.
pub fn collect_rooms(
    mut rooms: ResMut<Rooms>,
    camera: Option<Res<CameraState>>,
    listener: Query<&GlobalTransform, With<MainCamera>>,
    consists: Consists,
    transforms: Query<&GlobalTransform>,
) {
    rooms.of_unit.clear();
    rooms.inside.clear();
    let Some(listener) = listener.iter().next().map(GlobalTransform::translation) else {
        return;
    };
    let mode = camera.map(|c| c.mode);
    for (head, chain, rail, ai) in &consists {
        let members: Vec<Entity> = std::iter::once(head).chain(behind(chain, rail)).collect();
        let boxes: Vec<GlobalTransform> = members
            .iter()
            .filter_map(|unit| transforms.get(*unit).ok().copied())
            .collect();
        let index = rooms.inside.len();
        let view = if ai { foreign_view(mode) } else { mode };
        rooms
            .inside
            .push(listener_in_consist(view, &boxes, listener));
        rooms
            .of_unit
            .extend(members.into_iter().map(|unit| (unit, index)));
    }
}
