//! Unit tests for `super` (`job.rs`).

use super::*;

#[test]
fn car_park_value_selects_the_parking_list() {
    let file = |v| parklist_file_name(parklist_selector(v));
    assert_eq!(file(None), "parklist_p.txt");
    assert_eq!(file(Some("")), "parklist_p.txt");
    assert_eq!(file(Some("0")), "parklist_p.txt");
    assert_eq!(file(Some("1")), "parklist_p_1.txt");
    assert_eq!(file(Some(" 2 ")), "parklist_p_2.txt");
    assert_eq!(file(Some("Trabant")), "parklist_p.txt");
}

/// A fresh install folder under the test binary's scratch directory (no catalogue beside it).
fn humans_install(name: &str) -> std::path::PathBuf {
    let exe = std::env::current_exe().expect("test binary path");
    let root = exe
        .with_file_name("test-scratch")
        .join(format!("driver-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("Humans/Other")).unwrap();
    root
}

#[test]
fn driver_profile_is_found_in_the_install_without_a_catalogue() {
    let root = humans_install("found");
    std::fs::write(root.join("Humans/Other/man01.hum"), "x").unwrap();
    std::fs::write(root.join("Humans/Other/driver1.hum"), "x").unwrap();
    let picked = resolve::pick_driver_human(&root, None)
        .expect("the install holds .hum profiles, so one must be picked");
    assert!(
        picked.ends_with("Humans/Other/driver1.hum"),
        "the driver profile wins over the passenger pool, got {}",
        picked.display()
    );
}

#[test]
fn no_driver_profile_is_reported_only_when_the_install_has_none() {
    let root = humans_install("none");
    assert_eq!(resolve::pick_driver_human(&root, None), None);
}
