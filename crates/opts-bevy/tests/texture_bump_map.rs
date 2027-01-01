//! The bump-map binding of the model loader (OPTS-101): a dangling `[matl_bumpmap]` falls back
//! like a texture and is reported once; no bump map binds nothing. Synthetic files only.

use bevy::asset::Assets;
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::pbr::StandardMaterial;
use opts_bevy::{ContentCache, ContentLoader, OmsiInstall};
use std::path::PathBuf;

#[allow(dead_code)]
#[path = "texture_fallback_chain/support.rs"]
mod support;
use support::{dds, install, write};

/// Binds `bump` as the normal map of a fresh material through `apply_bump_map`; returns the
/// normal map's width (`None` when no normal map was bound).
fn bump_width(
    install: &OmsiInstall,
    cache: &mut ContentCache,
    bump: Option<&str>,
    dirs: &[PathBuf],
) -> Option<u32> {
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    let mut images = Assets::<Image>::default();
    let mut material = StandardMaterial::default();
    let mut loader = ContentLoader {
        install,
        cache,
        meshes: &mut meshes,
        materials: &mut materials,
        glass_materials: None,
        images: &mut images,
    };
    loader.apply_bump_map(&mut material, bump, dirs);
    let handle = material.normal_map_texture?;
    images.get(&handle).map(Image::width)
}

#[test]
fn a_dangling_bump_map_falls_back_to_the_dds_of_the_same_base_name() {
    let (root, tex) = install("bump_dds");
    write(&tex.join("Stein_bump.dds"), &dds(2));
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        bump_width(
            &install,
            &mut cache,
            Some("Stein_bump.bmp"),
            std::slice::from_ref(&tex)
        ),
        Some(2)
    );
    assert!(cache.stats.failures.is_empty());
}

#[test]
fn a_dangling_bump_map_is_reported_once_and_binds_nothing() {
    let (root, tex) = install("bump_missing");
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        bump_width(
            &install,
            &mut cache,
            Some("Nope_bump.bmp"),
            std::slice::from_ref(&tex)
        ),
        None
    );
    assert_eq!(
        bump_width(
            &install,
            &mut cache,
            Some("Nope_bump.bmp"),
            std::slice::from_ref(&tex)
        ),
        None
    );
    assert_eq!(cache.stats.failures.len(), 2);
    assert_eq!(cache.reported_missing.len(), 1);
    assert!(cache.reported_missing.contains("nope_bump.bmp"));
}

#[test]
fn no_bump_map_binds_nothing_and_reports_nothing() {
    let (root, tex) = install("bump_none");
    let install = OmsiInstall::new(&root);
    let mut cache = ContentCache::default();
    assert_eq!(
        bump_width(&install, &mut cache, None, std::slice::from_ref(&tex)),
        None
    );
    assert!(cache.stats.failures.is_empty());
    assert!(cache.reported_missing.is_empty());
}
