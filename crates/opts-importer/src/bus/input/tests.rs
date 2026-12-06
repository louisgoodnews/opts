//! Tests of the simulation inputs: each field equals the value `BusManifest::parse` gives.

use super::*;

const FULL: &str = "[mass]\n11.5\n1.0\n2.0\n3.0\n\n[boundingbox]\n2.5\n12\n3.2\n0\n6\n1.6\n\n\
[newachse]\nachse_long\n5.2\nachse_maxwidth\n2.4\nachse_minwidth\n2.0\n\
achse_raddurchmesser\n1.0\nachse_feder\n900\nachse_maxforce\n4000\nachse_daempfer\n60\n\
achse_antrieb\n1\n\n\
[newachse]\nachse_long\n-3.1\nachse_raddurchmesser\n1.1\n\n\
[schwerpunkt]\n0.95\n[rollwiderstand]\n2100\n[momentofintertia]\n4.0\n5.0\n6.0\n\
[script]\n2\na.osc\nb.osc\n[constfile]\n1\nconst.txt\n\
[varnamelist]\n1\nvars.txt\n[stringvarnamelist]\n1\nstrings.txt\n";

/// The parser's manifest and the simulation inputs filled from it.
fn both(text: &str) -> (BusManifest, VehicleInput) {
    let m = BusManifest::parse(text).unwrap();
    let v = vehicle_input_from_manifest(&m);
    (m, v)
}

#[test]
fn the_singular_fields_equal_the_parser_values() {
    let (m, v) = both(FULL);
    assert_eq!(v.mass_tonnes, m.mass_tonnes);
    assert_eq!(v.mass_tonnes, Some(11.5));
    assert_eq!(v.bounding_box, Some(([2.5, 12.0, 3.2], [0.0, 6.0, 1.6])));
    assert_eq!(
        v.bounding_box,
        m.bounding_box.map(|(a, b)| (a.to_array(), b.to_array()))
    );
    assert_eq!(
        v.centre_of_gravity_height,
        m.extras.centre_of_gravity_height
    );
    assert_eq!(v.centre_of_gravity_height, Some(0.95));
    assert_eq!(v.inertia_t_m2, m.extras.inertia_t_m2);
    assert_eq!(v.inertia_t_m2, Some([4.0, 5.0, 6.0]));
    assert_eq!(v.roll_resistance_n, m.extras.roll_resistance_n);
    assert_eq!(v.roll_resistance_n, Some(2100.0));
}

#[test]
fn every_axle_field_equals_the_parser_value() {
    let (m, v) = both(FULL);
    assert_eq!(v.axles.len(), m.axles.len());
    assert_eq!(v.axles.len(), 2);
    for (got, want) in v.axles.iter().zip(&m.axles) {
        assert_eq!(got.longitudinal_m, want.longitudinal_m);
        assert_eq!(got.max_width_m, want.max_width_m);
        assert_eq!(got.min_width_m, want.min_width_m);
        assert_eq!(got.wheel_diameter_m, want.wheel_diameter_m);
        assert_eq!(got.spring_rate, want.spring_rate);
        assert_eq!(got.max_force, want.max_force);
        assert_eq!(got.damping, want.damping);
        assert_eq!(got.is_driven, want.is_driven);
    }
    let front = &v.axles[0];
    assert_eq!(front.longitudinal_m, 5.2);
    assert_eq!(front.max_width_m, Some(2.4));
    assert_eq!(front.min_width_m, Some(2.0));
    assert_eq!(front.wheel_diameter_m, Some(1.0));
    assert_eq!(front.spring_rate, Some(900.0));
    assert_eq!(front.max_force, Some(4000.0));
    assert_eq!(front.damping, Some(60.0));
    assert!(front.is_driven);
    assert!(!v.axles[1].is_driven);
    assert_eq!(v.axles[1].max_width_m, None);
}

#[test]
fn the_file_lists_equal_the_parser_lists_in_order() {
    let (m, v) = both(FULL);
    assert_eq!(v.scripts, m.scripts);
    assert_eq!(v.scripts, vec!["a.osc", "b.osc"]);
    assert_eq!(v.constfiles, m.constfiles);
    assert_eq!(v.constfiles, vec!["const.txt"]);
    assert_eq!(v.varnamelists, m.varnamelists);
    assert_eq!(v.stringvarnamelists, m.stringvarnamelists);
    assert_eq!(v.stringvarnamelists, vec!["strings.txt"]);
}

#[test]
fn a_repeated_mass_block_keeps_the_last_parsable_value() {
    let (m, v) = both("[mass]\n11.5\n[mass]\n9.0\n[mass]\nheavy\n");
    assert_eq!(v.mass_tonnes, m.mass_tonnes);
    assert_eq!(v.mass_tonnes, Some(9.0));
}

#[test]
fn a_repeated_mass_block_keeps_the_last_nonzero_inertia_triple() {
    let (m, v) = both("[mass]\n10\n1\n2\n3\n[mass]\n10\n0\n0\n0\n");
    assert_eq!(v.inertia_t_m2, m.extras.inertia_t_m2);
    assert_eq!(v.inertia_t_m2, Some([1.0, 2.0, 3.0]));
}

#[test]
fn a_repeated_newachse_block_appends_an_axle() {
    let (m, v) = both("[newachse]\nachse_long\n1.2\n[newachse]\nachse_long\n-1.4\n");
    assert_eq!(v.axles.len(), 2);
    assert_eq!(v.axles.len(), m.axles.len());
    assert_eq!(v.axles[0].longitudinal_m, 1.2);
    assert_eq!(v.axles[1].longitudinal_m, -1.4);
    assert_eq!(v.axles[1].longitudinal_m, m.axles[1].longitudinal_m);
}

#[test]
fn a_repeated_achse_key_inside_one_block_keeps_the_last_value() {
    let (m, v) = both(
        "[newachse]\nachse_long\n1.2\nachse_long\n2.2\nachse_maxwidth\n2.0\nachse_maxwidth\nx\n",
    );
    assert_eq!(v.axles.len(), 1);
    assert_eq!(v.axles[0].longitudinal_m, 2.2);
    assert_eq!(v.axles[0].max_width_m, m.axles[0].max_width_m);
    assert_eq!(v.axles[0].max_width_m, None);
}

#[test]
fn a_repeated_schwerpunkt_block_keeps_the_last_value_even_when_unparsable() {
    let (m, v) = both("[schwerpunkt]\n0.55\n[schwerpunkt]\nlow\n");
    assert_eq!(
        v.centre_of_gravity_height,
        m.extras.centre_of_gravity_height
    );
    assert_eq!(v.centre_of_gravity_height, None);
}

#[test]
fn a_repeated_script_block_appends_its_entries() {
    let (m, v) = both("[script]\n1\na.osc\n[script]\n1\nb.osc\n");
    assert_eq!(v.scripts, m.scripts);
    assert_eq!(v.scripts, vec!["a.osc", "b.osc"]);
}

#[test]
fn a_manifest_without_the_keywords_gives_empty_inputs() {
    let (_, v) = both("[description]\nBus\n[end]\n");
    assert_eq!(v, VehicleInput::default());
}

#[test]
fn the_text_and_bytes_entries_equal_the_manifest_route() {
    let v = both(FULL).1;
    assert_eq!(vehicle_input_from_text(FULL).unwrap(), v);
    assert_eq!(vehicle_input_from_bytes(FULL.as_bytes()).unwrap(), v);
}
