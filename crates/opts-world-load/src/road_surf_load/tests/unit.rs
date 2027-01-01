//! Unit tests of `opts-world-load/src/road_surf_load.rs`.

use super::*;

#[test]
fn a_surf_is_looked_for_under_the_reference_and_the_other_image_extensions() {
    let n = beside_names("koppstein_1.bmp", "surf");
    assert_eq!(n[0], "koppstein_1.bmp.surf");
    assert!(n.contains(&"koppstein_1.dds.surf".to_string()));
    assert_eq!(n.iter().filter(|s| *s == "koppstein_1.bmp.surf").count(), 1);
}

#[test]
fn the_surface_type_is_read_from_the_texture_property_file() {
    assert_eq!(surface_type("[moisture]\n1\n\n[surface]\n2\n"), 2);
    assert_eq!(surface_type("\t[surface] tutorial\n[puddles]\n"), 0);
    assert_eq!(surface_type("[surface]\r\n\r\n15\r\n"), 15);
}
