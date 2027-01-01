//! Unit tests of `opts-bevy/src/model/moisture.rs`.

use super::*;

#[test]
fn a_moisture_file_marks_its_name_and_a_missing_one_stays_dry() {
    let mut map = HashMap::new();
    record_moisture(
        &mut map,
        "Str_Asphdrk.bmp",
        Some("[moisture]\n[surface]\n6\n"),
    );
    record_moisture(&mut map, "gras1.dds", None);
    record_moisture(&mut map, "plain.bmp", Some("[puddles]\n"));
    assert!(takes_wetness(&map, Some("str_asphdrk.bmp")));
    assert!(takes_wetness(&map, Some(" STR_ASPHDRK.BMP ")));
    assert!(!takes_wetness(&map, Some("gras1.dds")));
    assert!(!takes_wetness(&map, Some("plain.bmp")));
    assert!(!takes_wetness(&map, Some("unknown.bmp")));
    assert!(!takes_wetness(&map, None));
}

#[test]
fn the_first_record_of_a_name_wins() {
    let mut map = HashMap::new();
    record_moisture(&mut map, "a.bmp", Some("[moisture]\n"));
    record_moisture(&mut map, "a.bmp", Some("[puddles]\n"));
    assert!(takes_wetness(&map, Some("a.bmp")));
}

#[test]
fn the_property_file_is_named_after_the_image() {
    assert_eq!(
        cfg_path(Path::new("/x/Texture/str_asphdrk.bmp")),
        Path::new("/x/Texture/str_asphdrk.bmp.cfg")
    );
}
