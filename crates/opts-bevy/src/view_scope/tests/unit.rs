//! Unit tests of `opts-bevy/src/view_scope.rs`.

use super::*;

fn flags(raw: u32) -> ViewpointFlags {
    ViewpointFlags::new(raw)
}

#[test]
fn only_single_sided_meshes_are_scoped() {
    assert!(ViewScope::of(flags(0)).is_none(), "always");
    assert!(ViewScope::of(flags(3)).is_none(), "both sides");
    assert!(
        ViewScope::of(flags(4)).is_none(),
        "AI only is dropped by the loader"
    );
    assert_eq!(
        ViewScope::of(flags(1)).map(|s| (s.outside, s.inside)),
        Some((true, false))
    );
    assert_eq!(
        ViewScope::of(flags(2)).map(|s| (s.outside, s.inside)),
        Some((false, true))
    );
    // The exterior mirror of the Hamburg buses: outside plus AI.
    assert_eq!(
        ViewScope::of(flags(5)).map(|s| (s.outside, s.inside)),
        Some((true, false))
    );
    assert_eq!(
        ViewScope::of(flags(6)).map(|s| (s.outside, s.inside)),
        Some((false, true))
    );
    assert!(ViewScope::of(flags(7)).is_none());
}

#[test]
fn cockpit_and_passenger_look_from_inside() {
    assert!(camera_is_inside(CameraMode::Cockpit));
    assert!(camera_is_inside(CameraMode::Passenger));
    for m in [CameraMode::External, CameraMode::FreeRoam, CameraMode::Ego] {
        assert!(!camera_is_inside(m));
    }
}

fn app_with(mode: CameraMode) -> App {
    let mut app = App::new();
    app.insert_resource(CameraState {
        mode,
        ..CameraState::default()
    });
    app.add_systems(Update, apply_view_scope);
    app
}

#[test]
fn the_twin_mirror_meshes_never_show_together() {
    let mut app = app_with(CameraMode::External);
    let outer = app
        .world_mut()
        .spawn((ViewScope::of(flags(5)).unwrap(), Visibility::Inherited))
        .id();
    let inner = app
        .world_mut()
        .spawn((ViewScope::of(flags(2)).unwrap(), Visibility::Inherited))
        .id();
    let both = app.world_mut().spawn(Visibility::Inherited).id();
    let vis = |app: &App, e| *app.world().get::<Visibility>(e).unwrap();
    app.update();
    assert_eq!(vis(&app, outer), Visibility::Inherited);
    assert_eq!(vis(&app, inner), Visibility::Hidden);
    app.world_mut().resource_mut::<CameraState>().mode = CameraMode::Cockpit;
    app.update();
    assert_eq!(vis(&app, outer), Visibility::Hidden);
    assert_eq!(vis(&app, inner), Visibility::Inherited);
    app.world_mut().resource_mut::<CameraState>().mode = CameraMode::FreeRoam;
    app.update();
    assert_eq!(vis(&app, outer), Visibility::Inherited);
    assert_eq!(vis(&app, inner), Visibility::Hidden);
    assert_eq!(vis(&app, both), Visibility::Inherited);
}
