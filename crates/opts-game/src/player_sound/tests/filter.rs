//! The cabin filter (OPTS-296): another vehicle's trigger sounds are attenuated when the camera is
//! in the player's cabin, and only then.

use opts_bevy::{AiVariables, CameraMode, CameraState, PlayerVehicle};

use super::*;
use crate::sound_logic::CabinFilter;

/// An exterior door one-shot: `[viewpoint]` 5.
const DOOR: &str =
    "[sound]\nd.wav\n1\n[3d]\n0\n0\n0\n50\n[viewpoint]\n5\n[trigger]\nev_door_open\n";

/// Raises the door event and returns the gains of the one-shots it started.
fn door_gains(foreign: bool, mode: CameraMode) -> Vec<f32> {
    let name = format!("filter-{foreign}-{mode:?}");
    let mut r = rig(&name, DOOR, "{frame}\n{end}");
    r.app
        .insert_resource(CabinFilter { gain: 0.25 })
        .insert_resource(CameraState {
            mode,
            ..Default::default()
        });
    let root = r.root;
    if foreign {
        r.app
            .world_mut()
            .entity_mut(root)
            .insert(AiVariables::default());
        // The player's own vehicle stands elsewhere.
        r.app.world_mut().spawn((
            PlayerVehicle,
            Transform::from_xyz(0.0, 0.0, 100.0),
            Visibility::default(),
        ));
    } else {
        r.app.world_mut().entity_mut(root).insert(PlayerVehicle);
    }
    for _ in 0..300 {
        let mut q = r.app.world_mut().query::<&mut VehicleScripts>();
        for mut s in q.iter_mut(r.app.world_mut()) {
            s.raised.push("ev_door_open".into());
        }
        if run_once(&mut r.app) {
            break;
        }
    }
    emitters(&mut r.app).iter().map(|e| e.gain).collect()
}

/// One frame; whether a one-shot has started.
fn run_once(app: &mut App) -> bool {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_millis(100));
    app.update();
    std::thread::sleep(std::time::Duration::from_millis(5));
    !emitters(app).is_empty()
}

#[test]
fn another_vehicles_door_is_filtered_in_the_cabin() {
    let gains = door_gains(true, CameraMode::Cockpit);
    assert!(
        !gains.is_empty() && gains.iter().all(|g| (g - 0.25).abs() < 1e-6),
        "the exterior door of another vehicle, filtered in the cockpit: {gains:?}"
    );
}

#[test]
fn another_vehicles_door_is_unfiltered_outside() {
    let gains = door_gains(true, CameraMode::External);
    assert!(
        !gains.is_empty() && gains.iter().all(|g| (g - 1.0).abs() < 1e-6),
        "no filter in the external view: {gains:?}"
    );
}

#[test]
fn the_players_own_door_is_never_filtered() {
    let gains = door_gains(false, CameraMode::External);
    assert!(
        !gains.is_empty() && gains.iter().all(|g| (g - 1.0).abs() < 1e-6),
        "the player's own sounds keep their level: {gains:?}"
    );
}

#[test]
fn the_default_filter_is_neutral() {
    assert_eq!(CabinFilter::default().gain, 1.0);
}
