//! Unit tests for `super` (`sky.rs`).

use super::*;

/// With a second `Camera3d` (a reflection mirror) the dome still follows only the main camera.
#[test]
fn the_dome_follows_the_main_camera_not_a_mirror_camera() {
    let mut app = App::new();
    app.insert_resource(SessionEnvironment::default())
        .add_systems(Update, place_sky_dome);
    let main_pos = Vec3::new(10.0, 2.0, -30.0);
    app.world_mut().spawn((
        Camera3d::default(),
        opts_bevy::MainCamera,
        GlobalTransform::from_translation(main_pos),
    ));
    app.world_mut().spawn((
        Camera3d::default(),
        Name::new("MirrorCamera"),
        GlobalTransform::from_translation(Vec3::new(-500.0, 1.0, 400.0)),
    ));
    let dome = app.world_mut().spawn((SkyDome, Transform::default())).id();
    app.update();
    assert_eq!(
        app.world().get::<Transform>(dome).unwrap().translation,
        main_pos
    );
}

/// A bare install with two weather presets: `Blue` (no clouds) and `Grey` (an overcast layer).
fn weather_install(test: &str) -> std::path::PathBuf {
    let root = std::env::current_exe()
        .expect("exe")
        .with_file_name("test-scratch")
        .join(format!("opts297-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("Weather")).expect("dir");
    let preset = |name: &str, clouds: &str| {
        let text = format!(
            "[name]\n{name}\n\n[fog]\n20000\n0.5\n\n[wind]\n200\n3\n\n[temp]\n15\n8\n\n\
             [press]\n1013\n\n{clouds}[precip]\n0\n0\n0\n15\n0\n"
        );
        std::fs::write(root.join(format!("Weather/{name}.owt")), text).expect("owt");
    };
    preset("Blue", "");
    preset("Grey", "[clouds]\nOvercast 1\n500\n\n");
    std::fs::write(
        root.join("Weather/clouds.cfg"),
        "[cloudtype]\nOvercast 1\nOvc.dds\n500\novc\n",
    )
    .expect("clouds.cfg");
    root
}

/// A white-sunlight sky, as `envir.cfg` would give it.
fn white_sky() -> Sky {
    let table = [[1.0; 3]; 5];
    let pixel = || CpuImage {
        width: 1,
        height: 1,
        rgba: vec![255; 4],
    };
    Sky {
        config: EnvirConfig {
            sky_textures: Vec::new(),
            twilight: (-6.0, 6.0),
            light_a: table,
            light_b: table,
            light_c: table,
        },
        textures: [pixel(), pixel(), pixel()],
        image: Handle::default(),
        last_refresh: 0.0,
        last_revision: None,
        last_hdr: None,
        last_fog_clear: 0,
    }
}

/// OPTS-297: the weather files drive the sun light, both under the data-driven sky and in the
/// fallback light.
#[test]
fn the_lighting_follows_the_weather_and_cloud_files() {
    let root = weather_install("files");
    let light = |id: &str| {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, opts_bevy::EnvironmentPlugin))
            .insert_resource(opts_bevy::WeatherCatalogue::read(&root).expect("weather folder"));
        app.world_mut()
            .write_message(opts_bevy::EnvironmentChange::reset(
                opts_bevy::CalendarDate::new(1994, 6, 1),
                12.0 * 3600.0,
                id,
            ));
        app.update();
        let env = app.world().resource::<SessionEnvironment>();
        let (_, sun) = sun_light(&white_sky(), env, 45.0);
        let fallback = crate::in_game::world::fallback_lighting(45.0, 180.0, env.weather_kind());
        (sun, fallback.illuminance)
    };
    let (blue, grey) = (light("Blue"), light("Grey"));
    assert_eq!(
        blue,
        (SUN_ILLUMINANCE, 18_000.0),
        "no cloud layer in the file"
    );
    assert!(
        (grey.0 - SUN_ILLUMINANCE * 0.55).abs() < 1.0 && grey.1 == 7_000.0,
        "the overcast layer of the file dims both lights: {grey:?}"
    );
}

/// OPTS-297: without `envir.cfg` there is no data-driven sky, so the loading stage takes the
/// fallback light.
#[test]
fn an_install_without_envir_cfg_has_no_data_driven_sky() {
    let mut app = App::new();
    let err = spawn_sky(
        &mut app.world_mut().commands(),
        &mut Assets::default(),
        &mut Assets::default(),
        &mut Assets::default(),
        &weather_install("no-envir"),
    );
    assert_eq!(err, Err("envir.cfg not found".to_owned()));
}
