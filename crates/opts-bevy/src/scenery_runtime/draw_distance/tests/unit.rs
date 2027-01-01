//! Unit tests of `opts-bevy/src/scenery_runtime/draw_distance.rs`.

use super::*;
use std::time::Duration;

#[test]
fn border_objects_do_not_flicker() {
    assert!(!is_culled(500.0, 10.0, 500.0, false));
    assert!(is_culled(511.0, 10.0, 500.0, false));
    // Culled objects stay culled until they are well inside.
    assert!(is_culled(505.0, 10.0, 500.0, true));
    assert!(!is_culled(485.0, 10.0, 500.0, true));
}

fn app() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<SceneryDrawDistance>()
        .add_systems(Update, scenery_draw_distance_system);
    app.world_mut().spawn((
        Camera::default(),
        crate::MainCamera,
        GlobalTransform::default(),
    ));
    app
}

fn object(app: &mut App, x: f32) -> Entity {
    app.world_mut()
        .spawn((
            SceneryDrawRoot,
            GlobalTransform::from_xyz(x, 0.0, 0.0),
            Visibility::Inherited,
        ))
        .id()
}

fn pass(app: &mut App) {
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_secs(1));
    app.update();
}

#[test]
fn far_objects_hide_and_come_back() {
    let mut app = app();
    let near = object(&mut app, 100.0);
    let far = object(&mut app, 900.0);
    pass(&mut app);
    assert_eq!(
        app.world().get::<Visibility>(far),
        Some(&Visibility::Inherited)
    );

    app.world_mut().resource_mut::<SceneryDrawDistance>().metres = Some(400.0);
    pass(&mut app);
    assert_eq!(
        app.world().get::<Visibility>(near),
        Some(&Visibility::Inherited)
    );
    assert_eq!(
        app.world().get::<Visibility>(far),
        Some(&Visibility::Hidden)
    );
    assert!(app.world().get::<DistanceCulled>(far).is_some());

    app.world_mut().resource_mut::<SceneryDrawDistance>().metres = None;
    pass(&mut app);
    assert_eq!(
        app.world().get::<Visibility>(far),
        Some(&Visibility::Inherited)
    );
    assert!(app.world().get::<DistanceCulled>(far).is_none());
}

#[test]
fn objects_hidden_by_others_stay_hidden() {
    let mut app = app();
    let e = object(&mut app, 100.0);
    *app.world_mut().get_mut::<Visibility>(e).unwrap() = Visibility::Hidden;
    app.world_mut().resource_mut::<SceneryDrawDistance>().metres = Some(400.0);
    pass(&mut app);
    app.world_mut().resource_mut::<SceneryDrawDistance>().metres = None;
    pass(&mut app);
    assert_eq!(app.world().get::<Visibility>(e), Some(&Visibility::Hidden));
}
