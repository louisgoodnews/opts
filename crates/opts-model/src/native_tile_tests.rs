//! Round trips of the native tile TOML form.

use crate::native_tile::{NativeObject, NativeTile};

fn object(id_code: u64, pitch: Option<f32>) -> NativeObject {
    NativeObject {
        id_code,
        sco_file: "Sceneryobjects/Generic/car_park.sco".into(),
        position: [150.5, 120.25, 5.0],
        heading_deg: 90.0,
        pitch_deg: pitch,
        roll_deg: pitch.map(|p| -p),
        flag: 0,
        string_vars: vec!["label".into()],
    }
}

#[test]
fn a_tile_round_trips_through_toml() {
    let tile = NativeTile {
        schema: 1,
        objects: vec![object(42, Some(3.0)), object(43, None)],
    };
    let text = tile.to_toml().unwrap();
    assert_eq!(NativeTile::from_toml(&text).unwrap(), tile);
}

#[test]
fn the_written_form_is_one_table_per_object() {
    let tile = NativeTile {
        objects: vec![object(7, None)],
        ..NativeTile::default()
    };
    let text = tile.to_toml().unwrap();
    assert!(text.contains("schema = 1"));
    assert!(text.contains("[[object]]"));
    assert!(
        !text.contains("pitch_deg"),
        "absent optionals are not written: {text}"
    );
    assert!(!text.contains('\r'), "LF only");
}

#[test]
fn an_empty_tile_reads_as_schema_one_without_objects() {
    let tile = NativeTile::from_toml("").unwrap();
    assert_eq!(tile, NativeTile::default());
}

#[test]
fn a_wrong_field_type_is_an_error_not_a_default() {
    let text = "[[object]]\nid_code = \"42\"\nsco_file = \"a.sco\"\nposition = [0.0, 0.0, 0.0]\nheading_deg = 0.0\n";
    assert!(NativeTile::from_toml(text).is_err());
}

#[test]
fn an_id_above_i64_max_is_refused_by_the_toml_writer() {
    let tile = NativeTile {
        objects: vec![object(u64::MAX, None)],
        ..NativeTile::default()
    };
    assert!(tile.to_toml().is_err());
}
