//! Field-by-field parity of the scalar flags and values of the scenery record (M-0177 S9e3).

use super::*;
use glam::Vec3;
use opts_omsi::formats::scenery::SceneryObject;

#[test]
fn the_scalar_flags_and_values_copy_every_field_of_the_parser() {
    let parsed = SceneryObject {
        groups: vec!["Parks".into(), "Bänke".into()],
        complexity: Some(2),
        only_editor: true,
        depot: true,
        joinable: true,
        is_help_arrow: true,
        fixed: true,
        no_collision: true,
        no_shadow: true,
        render_type: Some("surface".into()),
        night_map_mode: Some(1),
        light_map_mapping: true,
        detail_factor: Some(0.5),
        no_distance_check: true,
        is_traffic_light: true,
        cog: Some(Vec3::new(0.1, -0.2, 0.3)),
        crashmode_pole: Some((4.0, 0.25)),
        passenger_cabin: Some("passengercabin.cfg".into()),
        warnings: vec!["bad [newanim]".into()],
        ..SceneryObject::default()
    };
    let r = scenery_from_object(&parsed);
    assert_eq!(r.groups, ["Parks", "Bänke"]);
    assert_eq!(r.complexity, Some(2));
    assert!(r.only_editor && r.depot && r.joinable && r.is_help_arrow && r.fixed);
    assert!(r.no_collision && r.no_shadow && r.light_map_mapping && r.no_distance_check);
    assert!(r.is_traffic_light);
    assert_eq!(r.render_type.as_deref(), Some("surface"));
    assert_eq!(r.night_map_mode, Some(1));
    assert_eq!(r.detail_factor, Some(0.5));
    assert_eq!(r.cog, Some([0.1, -0.2, 0.3]));
    assert_eq!(r.crashmode_pole, Some((4.0, 0.25)));
    assert_eq!(r.passenger_cabin.as_deref(), Some("passengercabin.cfg"));
    assert_eq!(r.warnings, ["bad [newanim]"]);
}
