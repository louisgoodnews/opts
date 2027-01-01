//! Unit tests of `opts-importer/src/map_spline.rs`.

use super::*;
use opts_model::day;
use opts_omsi::formats::map::lists::day as parser_day;

#[test]
fn a_spline_instance_copies_every_field() {
    let mut parsed = MapSplineInstance {
        flag: 2,
        sli_file: "Splines/road.sli".into(),
        id_code: 77,
        conn_id_1: 3,
        conn_id_2: 4,
        position: Default::default(),
        heading_deg: 90.0,
        length_m: 12.5,
        radius_m: 0.0,
        gradient_start: 0.01,
        gradient_end: -0.02,
        has_height_profile: true,
        mirrored: true,
        raw_params: vec!["a".into(), "b".into()],
    };
    parsed.position.x = 1.0;
    parsed.position.y = 2.5;
    parsed.position.z = -3.0;
    let r = spline_instance_from(&parsed);
    assert_eq!(r.flag, 2);
    assert_eq!(r.sli_file, "Splines/road.sli");
    assert_eq!((r.id_code, r.conn_id_1, r.conn_id_2), (77, 3, 4));
    assert_eq!(r.position, [1.0, 2.5, -3.0]);
    assert_eq!(r.heading_deg, 90.0);
    assert_eq!(r.length_m, 12.5);
    assert_eq!(r.radius_m, 0.0);
    assert_eq!(r.gradient_start, 0.01);
    assert_eq!(r.gradient_end, -0.02);
    assert!(r.has_height_profile && r.mirrored);
    assert_eq!(r.raw_params, vec!["a", "b"]);
}

#[test]
fn the_record_height_offset_equals_the_parser_at_every_station() {
    for (raw, has_profile) in [
        (vec!["a".into(), "b".into(), "1.5".into()], true),
        (vec!["a".into(), "b".into(), "0".into()], true),
        (vec!["a".into(), "b".into(), "1.5".into()], false),
    ] {
        let parsed = MapSplineInstance {
            flag: 0,
            sli_file: String::new(),
            id_code: 0,
            conn_id_1: 0,
            conn_id_2: 0,
            position: Default::default(),
            heading_deg: 0.0,
            length_m: 20.0,
            radius_m: 0.0,
            gradient_start: 0.02,
            gradient_end: -0.05,
            has_height_profile: has_profile,
            mirrored: false,
            raw_params: raw,
        };
        let r = spline_instance_from(&parsed);
        for s in [0.0_f32, 3.0, 6.25, 12.5, 20.0, 25.0] {
            assert_eq!(r.height_offset(s), parsed.height_offset(s), "s = {s}");
        }
        assert_eq!(r.explicit_rise(), parsed.explicit_rise());
    }
}

#[test]
fn the_day_bits_match_the_parser() {
    assert_eq!(day::WEEKDAY, parser_day::WEEKDAY);
    assert_eq!(day::SATURDAY, parser_day::SATURDAY);
    assert_eq!(day::SUNDAY, parser_day::SUNDAY);
}

#[test]
fn a_density_curve_copies_its_days_and_points() {
    let parsed = DensityProfile {
        days: day::WEEKDAY | day::SATURDAY,
        points: vec![(0.0, 0.5), (12.0, 1.0)],
    };
    let r = density_from(&parsed);
    assert_eq!(r.days, 3);
    assert_eq!(r.points, parsed.points);
}
