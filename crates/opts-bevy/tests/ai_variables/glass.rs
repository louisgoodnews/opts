//! Window glass follows its alpha scale variable.

use super::*;

/// MAN SD83: window glass (`Fenster.tga`, alpha 2, `[alphascale] Envir_Brightness`) is hidden at
/// night-time brightness 0, tinted in proportion to the brightness by day, on a private copy.
#[test]
fn glass_follows_its_alpha_scale_variable() {
    let mut app = app();
    let owner = app.world_mut().spawn(AiVariables::default()).id();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            base_color: Color::srgba(0.0, 0.0, 0.0, 0.5),
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
    let glass = app
        .world_mut()
        .spawn((
            AlphaScaleBinding::new(owner, "Envir_Brightness"),
            MeshMaterial3d(handle.clone()),
            Visibility::Hidden,
        ))
        .id();
    let alpha = |app: &App| {
        let h = &app
            .world()
            .get::<MeshMaterial3d<StandardMaterial>>(glass)
            .unwrap()
            .0;
        app.world()
            .resource::<Assets<StandardMaterial>>()
            .get(h)
            .unwrap()
            .base_color
            .alpha()
    };
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(glass).unwrap(),
        Visibility::Hidden,
        "variable 0: no glass"
    );
    app.world_mut()
        .get_mut::<AiVariables>(owner)
        .unwrap()
        .set("envir_brightness", 1.0);
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(glass).unwrap(),
        Visibility::Inherited
    );
    assert!((alpha(&app) - 0.5).abs() < 1e-6);
    app.world_mut()
        .get_mut::<AiVariables>(owner)
        .unwrap()
        .set("envir_brightness", 0.4);
    app.update();
    assert!((alpha(&app) - 0.2).abs() < 1e-6, "base alpha 0.5 x 0.4");
    // The shared material is untouched.
    let shared = app
        .world()
        .resource::<Assets<StandardMaterial>>()
        .get(&handle)
        .unwrap()
        .base_color
        .alpha();
    assert!((shared - 0.5).abs() < 1e-6);
}

/// OPTS-142: a light-mapped window pane glows with AI light through its glass copy. The copy is made
/// private on first change; the shared copy keeps no light.
#[test]
fn light_mapped_glass_glows_through_its_copy() {
    use opts_bevy::glass::ext::{GlassExtension, GlassMaterial};
    let mut app = app();
    let owner = app.world_mut().spawn(AiVariables::default()).id();
    let handle = app
        .world_mut()
        .resource_mut::<Assets<GlassMaterial>>()
        .add(GlassMaterial {
            base: StandardMaterial::default(),
            extension: GlassExtension::default(),
        });
    let part = app
        .world_mut()
        .spawn((
            LightMapBinding::new(owner, "ai_light"),
            MeshMaterial3d(handle.clone()),
        ))
        .id();
    let light = |app: &App, e: Entity| {
        let h = &app
            .world()
            .get::<MeshMaterial3d<GlassMaterial>>(e)
            .unwrap()
            .0;
        app.world()
            .resource::<Assets<GlassMaterial>>()
            .get(h)
            .unwrap()
            .extension
            .light
            .x
    };
    app.update();
    assert_eq!(light(&app, part), 0.0, "variable 0: no light");
    app.world_mut()
        .get_mut::<AiVariables>(owner)
        .unwrap()
        .set("ai_light", 1.0);
    app.update();
    let g = opts_bevy::vehicle_lights::LIGHT_MAP_GAIN;
    assert!((light(&app, part) - g).abs() < 1e-6);
    let shared = app
        .world()
        .resource::<Assets<GlassMaterial>>()
        .get(&handle)
        .unwrap()
        .extension
        .light
        .x;
    assert_eq!(shared, 0.0, "the shared copy is untouched");
}
