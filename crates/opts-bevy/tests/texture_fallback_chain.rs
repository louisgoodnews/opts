//! The texture lookup of the model loader (OPTS-100): the candidate order of `find_texture`, a
//! dangling scenery name that falls back or is reported once, and a `..` that climbs above the
//! install root is not found. Synthetic files only, under `CARGO_TARGET_TMPDIR`.

use opts_bevy::{ContentCache, OmsiInstall};

#[allow(dead_code)]
#[path = "texture_fallback_chain/support.rs"]
mod support;
use support::{bmp, dds, install, load_width, write};

#[test]
fn an_exact_name_wins_over_the_dds_with_the_same_base_name() {
    let (root, tex) = install("exact");
    write(&tex.join("Wand.bmp"), &bmp(1));
    write(&tex.join("Wand.dds"), &dds(2));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        load_width(&install, &mut cache, "Wand.bmp", std::slice::from_ref(&tex)),
        Some(1)
    );
    assert!(cache.stats.failures.is_empty());
}

#[test]
fn a_dangling_bmp_falls_back_to_the_dds_of_the_same_base_name() {
    // The one fallback the spec records for OMSI (`textures.md`, T204).
    let (root, tex) = install("bmp_dds");
    write(&tex.join("Tor.dds"), &dds(2));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        load_width(&install, &mut cache, "Tor.bmp", std::slice::from_ref(&tex)),
        Some(2)
    );
    assert!(cache.stats.failures.is_empty());
    assert!(cache.reported_missing.is_empty());
}

#[test]
fn a_dangling_tga_falls_back_to_the_dds_as_an_opts_choice() {
    // OPTS's wider chain (not the spec's recorded OMSI rule; OPTS-100 decision (c)).
    let (root, tex) = install("tga_dds");
    write(&tex.join("Dach.dds"), &dds(2));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        load_width(&install, &mut cache, "Dach.tga", std::slice::from_ref(&tex)),
        Some(2)
    );
}

#[test]
fn the_dds_is_tried_before_the_other_extensions() {
    // Candidate order: exact, dds, bmp, tga, png, jpg. A `.tga` request with a `.bmp` and a `.dds`
    // present takes the `.dds`.
    let (root, tex) = install("order");
    write(&tex.join("Mix.bmp"), &bmp(1));
    write(&tex.join("Mix.dds"), &dds(2));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        load_width(&install, &mut cache, "Mix.tga", std::slice::from_ref(&tex)),
        Some(2)
    );
}

#[test]
fn a_dangling_name_with_no_file_is_not_found_and_reported_once() {
    let (root, tex) = install("missing");
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        load_width(&install, &mut cache, "Gone.bmp", std::slice::from_ref(&tex)),
        None
    );
    assert_eq!(cache.stats.failures.len(), 1);
    assert!(cache.stats.failures[0].starts_with("texture not found: Gone.bmp"));
    // A second material with the same name: still a failure (the sentinel counts it), but no
    // second report.
    assert_eq!(
        load_width(&install, &mut cache, "gone.BMP", std::slice::from_ref(&tex)),
        None
    );
    assert_eq!(cache.stats.failures.len(), 2);
    assert_eq!(cache.reported_missing.len(), 1);
    assert!(cache.reported_missing.contains("gone.bmp"));
}

#[test]
fn a_climb_above_the_install_root_is_not_found_and_does_not_panic() {
    let (root, tex) = install("escape");
    // `Leak.dds` sits outside the install root: four levels above the texture folder.
    let outside = root.parent().unwrap();
    write(&outside.join("Leak.dds"), &dds(2));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        load_width(
            &install,
            &mut cache,
            "..\\..\\..\\..\\Leak.bmp",
            std::slice::from_ref(&tex)
        ),
        None
    );
    assert_eq!(cache.stats.failures.len(), 1);
}
