//! The live trailer-front joint of an articulated head with three trailers pivots about the hitch
//! `H`, and the coupled trailer (unit 0) sets its yaw (M-0053, OPTS-075).
//!
//! This is the three-trailer case of `trailer_front_live.rs`: the same running simulation and the
//! same ground sweep, with a chain of three segments behind the head. The joint still reads unit 0
//! only, so it must turn by unit 0's angle and fix the hitch in every case; the second and third
//! units must exist in the consist.

use std::time::Duration;

use bevy::{math::DVec3, prelude::*, time::TimeUpdateStrategy};
use opts_bevy::articulation::TrailerFrontJoint;
use opts_bevy::{
    omsi_to_bevy_pos, vehicle_physics_step_system, ArticulatedChain, ArticulatedSegment,
    ArticulationPlugin, VehicleController, VehicleScripts,
};
use opts_sim::script::ScriptEngine;
use opts_sim::vehicle::ground::GroundSample;
use opts_sim::vehicle::inputs::GearPosition;

const HITCH: DVec3 = DVec3::new(0.0, -4.4, 0.4);
const STEERS: [f32; 4] = [0.2, 0.6, -0.2, -0.6];
const THROTTLE: f32 = 0.3;
/// Ground slopes `(d h/d x, d h/d y)`: flat, pitch (along the heading), roll (across).
const GROUNDS: [(f32, f32); 3] = [(0.0, 0.0), (0.0, 0.05), (0.05, 0.0)];

fn app() -> App {
    let mut app = App::new();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
        1.0 / 60.0,
    )));
    app.add_plugins(MinimalPlugins)
        .add_plugins(TransformPlugin)
        .add_plugins(ArticulationPlugin)
        .add_systems(FixedUpdate, vehicle_physics_step_system);
    app
}

/// The chain of trailers behind the head: one segment per trailer.
const TRAILERS: usize = 3;

fn trailer_segment(world: &mut World) -> Entity {
    let seg = ArticulatedSegment::new(Vec2::new(0.0, -5.0), Vec2::new(0.0, 1.0), -5.0, 52.5);
    world.spawn((seg, Transform::default())).id()
}

/// An articulated head with three trailers in a chain, and its trailer-front joint below the root.
fn spawn(app: &mut App, steering: f32) -> (Entity, Entity) {
    let mut controller = VehicleController::standard_bus(11_500.0, 5.85);
    controller.inputs_mut().set_parking_brake(false);
    controller.inputs_mut().set_gear(GearPosition::Drive);
    controller.inputs_mut().set_throttle(THROTTLE);
    controller.inputs_mut().set_steering(steering);
    let (engine, _) = ScriptEngine::from_sources(&[("t.osc", "{frame}\n{end}")]);
    let world = app.world_mut();
    let segments: Vec<Entity> = (0..TRAILERS).map(|_| trailer_segment(world)).collect();
    let root = world
        .spawn((
            controller,
            Transform::default(),
            ArticulatedChain { segments },
            VehicleScripts::new(engine),
        ))
        .id();
    let joint = world
        .spawn((
            TrailerFrontJoint { root, hitch: HITCH },
            Transform::IDENTITY,
        ))
        .id();
    (root, joint)
}

/// Settles the body of every unit on a plane of slope `(sx, sy)`, as the ground following does.
fn settle_ground(controller: &mut VehicleController, (sx, sy): (f32, f32)) {
    let samples: Vec<Option<GroundSample>> = controller
        .sim
        .ground_probes()
        .into_iter()
        .map(|p| {
            let h = p.points().map(|q| sx * q.x + sy * q.y);
            Some(GroundSample::from_heights(p, h))
        })
        .collect();
    for _ in 0..240 {
        controller.sim.apply_ground(&samples, 1.0 / 60.0);
    }
}

#[test]
fn three_trailer_joint_pivots_about_the_hitch_across_the_sweep() {
    let hitch_bevy = omsi_to_bevy_pos(HITCH.as_vec3());
    let mut cases = 0;
    for steering in STEERS {
        for ground in GROUNDS {
            let mut app = app();
            let (root, joint) = spawn(&mut app, steering);
            for _ in 0..900 {
                app.update();
            }
            {
                let mut controller = app.world_mut().get_mut::<VehicleController>(root).unwrap();
                settle_ground(&mut controller, ground);
            }
            app.update();
            let controller = app.world().get::<VehicleController>(root).unwrap();
            let case = format!("steer {steering:+.1} ground {ground:?}");
            let alpha = controller
                .sim
                .consist_alpha_rad(0)
                .expect("the first trailer");
            for unit in 1..TRAILERS {
                assert!(
                    controller.sim.consist_alpha_rad(unit).is_some(),
                    "{case}: trailer {unit} is missing from the consist"
                );
            }
            assert!(
                alpha.abs() > 0.02,
                "{case}: the first trailer did not turn: {alpha} rad"
            );
            let tf = *app.world().get::<Transform>(joint).unwrap();
            let pivot = tf.transform_point(hitch_bevy).distance(hitch_bevy);
            assert!(
                pivot < 1e-4,
                "{case}: the joint moves the hitch by {pivot} m"
            );
            cases += 1;
        }
    }
    println!("three-trailer sweep: {cases} cases");
    assert_eq!(cases, STEERS.len() * GROUNDS.len());
}
