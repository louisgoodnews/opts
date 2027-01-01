//! Unit tests of `opts-sim-pedestrian/src/pedestrian/switches.rs`.

use super::*;
use crate::pedestrian::{Gate, Travel};
use glam::Vec3;

fn lane(y: f32, gate: Option<Gate>) -> FootLane {
    let l = FootLane::new(
        vec![Vec3::new(0.0, y, 0.0), Vec3::new(0.0, y + 10.0, 0.0)],
        Travel::Both,
        1.0,
    )
    .unwrap();
    gate.map_or(l.clone(), |g| l.with_gate(g))
}

#[test]
fn a_key_returns_its_place() {
    let (x, y) = switch_place(switch_key(-1234.5, 87.25));
    assert_eq!((x, y), (-1234.5, 87.25));
}

#[test]
fn lanes_close_and_open_with_the_position_and_survive_a_tile_reload() {
    let key = switch_key(0.0, 0.0);
    let gate = |position| {
        Some(Gate {
            switch: key,
            position,
        })
    };
    let mut net = PedestrianNet::default();
    net.insert_tile(
        (0, 0),
        vec![lane(0.0, None), lane(20.0, gate(0)), lane(40.0, gate(1))],
    );
    let ids = net.switch_lanes(key).to_vec();
    assert_eq!(ids.len(), 2);
    assert!(!net.is_closed(ids[0]) && net.is_closed(ids[1]));
    net.set_switch_position(key, 1);
    assert!(net.is_closed(ids[0]) && !net.is_closed(ids[1]));
    net.insert_tile((0, 0), vec![lane(20.0, gate(0)), lane(40.0, gate(1))]);
    let again = net.switch_lanes(key).to_vec();
    assert_eq!(again.len(), 2, "the old registration is gone");
    assert_eq!(net.switch_position(key), 1, "the position is kept");
    net.remove_tile((0, 0));
    assert!(net.switch_lanes(key).is_empty());
}
