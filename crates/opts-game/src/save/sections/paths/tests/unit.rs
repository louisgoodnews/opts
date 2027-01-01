//! Unit tests of `opts-game/src/save/sections/paths.rs`.

use super::*;

#[test]
fn a_map_folder_must_be_one_plain_name() {
    assert_eq!(map_folder_name("Spandau"), Ok("Spandau"));
    for bad in ["", ".", "..", "../maps", "maps/../x", "a/b", "./x", "/etc"] {
        assert!(map_folder_name(bad).is_err(), "{bad:?} must be refused");
    }
}

#[test]
fn a_bus_path_with_a_parent_segment_is_refused_even_when_relative() {
    let root = Path::new("/opt/omsi");
    assert!(!bus_path_allowed(Path::new("../../etc/x.bus"), Some(root)));
    assert!(!bus_path_allowed(
        Path::new("/opt/omsi/maps/../../x.bus"),
        Some(root)
    ));
    assert!(bus_path_allowed(
        Path::new("Vehicles/Bus/bus.bus"),
        Some(root)
    ));
}

#[test]
fn an_absolute_bus_path_must_lie_inside_the_omsi_folders() {
    let root = Path::new("/opt/omsi");
    assert!(bus_path_allowed(
        Path::new("/opt/omsi/Vehicles/Bus/bus.bus"),
        Some(root)
    ));
    assert!(bus_path_allowed(
        Path::new("/opt/omsi/maps/x/bus.bus"),
        Some(root)
    ));
    assert!(!bus_path_allowed(Path::new("/etc/passwd"), Some(root)));
    assert!(!bus_path_allowed(
        Path::new("/opt/omsi-evil/x.bus"),
        Some(root)
    ));
}

#[cfg(windows)]
#[test]
fn a_rooted_or_drive_relative_bus_path_is_not_relative() {
    let root = Path::new(r"C:\omsi");
    for bad in [r"\Windows\x.bus", r"D:x.bus", r"C:x.bus"] {
        assert!(
            !bus_path_allowed(Path::new(bad), Some(root)),
            "{bad} must be refused"
        );
    }
}
