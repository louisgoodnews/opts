//! The panel's position lines and [`super::super::track_position`]'s readout.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use opts_core::formats::map::TileGrid;

use super::super::position::{format_pos, track_position};
use crate::in_game::omsi_world::{WorldPos, WorldStats};

const GRID: TileGrid = TileGrid::Uniform { pitch: 300.0 };

#[test]
fn a_missing_position_reads_not_available() {
    assert_eq!(format_pos("camera ", None, &GRID), "camera  N/A");
}

#[test]
fn the_world_line_keeps_the_decimetre_far_from_the_origin() {
    // 6 000 000 m east: f32 steps by 0.5 m there, so a line built from `world` would read .5.
    let p = WorldPos {
        tile: (20_000, 3),
        world: Vec3::new(6_000_123.5, 1_012.5, 4.25),
        local: Vec2::new(123.3, 112.5),
    };
    assert_eq!(
        format_pos("vehicle", Some(p), &GRID),
        "vehicle tile (20000, 3) local (123.3, 112.5) | world (6000123.3, 1012.5, 4.2)"
    );
}

fn tracked(rotation: Quat, at: Vec3) -> (WorldPos, f32) {
    let mut app = App::new();
    app.insert_resource(Time::<()>::default());
    app.insert_resource(WorldStats {
        start_tile: (2, -1),
        grid: GRID,
        ..default()
    });
    app.world_mut().spawn((
        GlobalTransform::from(Transform::from_translation(at).with_rotation(rotation)),
        opts_bevy::PlayerVehicle,
    ));
    app.world_mut()
        .run_system_once(track_position)
        .expect("track_position runs");
    let stats = app.world().resource::<WorldStats>();
    assert!(stats.position.camera.is_none(), "no camera was spawned");
    stats.position.vehicle.expect("the vehicle is tracked")
}

#[test]
fn the_vehicle_lands_in_the_tile_under_it() {
    // Bevy x east, z = -north, both from the start tile's corner.
    let (p, _) = tracked(Quat::IDENTITY, Vec3::new(310.0, 2.0, -20.0));
    assert_eq!(p.tile, (3, -1));
    assert!(
        (p.local - Vec2::new(10.0, 20.0)).length() < 1e-3,
        "{:?}",
        p.local
    );
    assert_eq!(p.world, Vec3::new(910.0, -280.0, 2.0));
}

#[test]
fn the_heading_turns_clockwise_from_north() {
    // A Bevy turn of +90° about +Y faces −X: west, which is 270° clockwise from north.
    for (yaw, heading) in [
        (0.0_f32, 0.0_f32),
        (90.0, 270.0),
        (-90.0, 90.0),
        (180.0, 180.0),
    ] {
        let (_, h) = tracked(Quat::from_rotation_y(yaw.to_radians()), Vec3::ZERO);
        let diff = (h - heading).rem_euclid(360.0);
        assert!(
            diff.min(360.0 - diff) < 1e-3,
            "yaw {yaw}: heading {h}, expected {heading}"
        );
    }
}
