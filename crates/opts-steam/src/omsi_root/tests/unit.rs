//! Unit tests of `opts-steam/src/omsi_root.rs`.

use super::*;

fn fake_install(tag: &str) -> PathBuf {
    let root = std::env::current_exe()
        .unwrap()
        .with_file_name("test-scratch")
        .join(format!("opts-root-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(root.join("maps/Grundorf")).expect("mkdir");
    std::fs::create_dir_all(root.join("Vehicles")).expect("mkdir");
    root
}

#[test]
fn an_install_needs_maps_and_vehicles() {
    let root = fake_install("valid");
    assert!(is_omsi_root(&root));
    assert!(!is_omsi_root(&root.join("maps")));
    let _ = std::fs::remove_dir_all(root);
}

#[test]
fn a_picked_subfolder_resolves_to_the_install() {
    let root = fake_install("sub");
    assert_eq!(root_from_selection(&root), Some(root.clone()));
    assert_eq!(
        root_from_selection(&root.join("maps/Grundorf")),
        Some(root.clone())
    );
    assert_eq!(
        root_from_selection(&root.join("Vehicles")),
        Some(root.clone())
    );
    assert_eq!(
        root_from_selection(
            &std::env::current_exe()
                .unwrap()
                .with_file_name("test-scratch")
        ),
        None
    );
    let _ = std::fs::remove_dir_all(root);
}
