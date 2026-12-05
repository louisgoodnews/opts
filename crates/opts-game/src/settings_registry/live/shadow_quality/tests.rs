//! Unit tests for the shadow quality presets (`super`, `shadow_quality.rs`).

use super::*;
use crate::settings::GameSettings;
use crate::settings_registry::live::sync_detail_distances;

#[test]
fn each_preset_sets_its_cascades_resolution_and_filter() {
    let low = preset_of("low").expect("low");
    assert_eq!(
        (low.cascades, low.resolution, low.filtering),
        (2, 1024, ShadowFilteringMethod::Hardware2x2)
    );
    let medium = preset_of("medium").expect("medium");
    assert_eq!(
        (medium.cascades, medium.resolution, medium.filtering),
        (3, 2048, ShadowFilteringMethod::Gaussian)
    );
    let high = preset_of("high").expect("high");
    assert_eq!(
        (high.cascades, high.resolution, high.filtering),
        (4, 4096, ShadowFilteringMethod::Gaussian)
    );
}

#[test]
fn every_resolution_is_a_power_of_two() {
    for level in ["low", "medium", "high"] {
        let p = preset_of(level).expect("a preset");
        assert!(p.resolution.is_power_of_two(), "{level}");
    }
}

#[test]
fn off_has_no_preset_and_neither_has_unknown_text() {
    assert_eq!(preset_of("off"), None);
    assert_eq!(preset_of("ultra"), None);
}

#[test]
fn auto_follows_the_hardware_profile_and_missing_profiles_get_medium() {
    assert_eq!(level_of("auto", None), "medium");
    assert_eq!(level_of("", None), "medium");
    let p = HardwareProfile::default();
    assert_eq!(level_of("auto", Some(&p)), recommended_shadow_quality(&p));
    assert_eq!(
        level_of("high", Some(&p)),
        "high",
        "an explicit choice wins"
    );
    assert_eq!(level_of("off", None), "off");
}

#[test]
fn the_setting_sets_the_sun_cascades_the_map_size_the_filter_and_the_switch() {
    let mut app = App::new();
    let mut settings = GameSettings::default();
    settings.set_raw(SHADOWS_KEY, "low");
    app.insert_resource(settings)
        .init_resource::<ShadowSwitch>()
        .init_resource::<DirectionalLightShadowMap>()
        .add_systems(Update, (sync_shadow_quality, sync_detail_distances).chain());
    app.world_mut().spawn(DirectionalLight::default());
    let camera = app.world_mut().spawn(Camera3d::default()).id();
    app.update();

    let cascades = app
        .world_mut()
        .query::<&bevy::light::CascadeShadowConfig>()
        .single(app.world())
        .unwrap()
        .bounds
        .len();
    assert_eq!(cascades, 2);
    assert_eq!(
        app.world().resource::<DirectionalLightShadowMap>().size,
        1024
    );
    assert_eq!(
        app.world().get::<ShadowFilteringMethod>(camera),
        Some(&ShadowFilteringMethod::Hardware2x2)
    );
    assert!(app.world().resource::<ShadowSwitch>().0);

    app.world_mut()
        .resource_mut::<GameSettings>()
        .set_raw(SHADOWS_KEY, "off");
    app.update();
    assert!(!app.world().resource::<ShadowSwitch>().0);
}
