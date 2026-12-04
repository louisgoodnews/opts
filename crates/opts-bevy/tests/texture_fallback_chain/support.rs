//! Shared helpers of the texture lookup tests: synthetic files and a loader over them.

use bevy::asset::Assets;
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::pbr::StandardMaterial;
use opts_bevy::{ContentCache, ContentLoader, OmsiInstall};
use std::path::{Path, PathBuf};

#[path = "../texture_material/synthetic.rs"]
mod synthetic;

/// A 24-bit bitmap of `width` x 1 pixels (rows padded to four bytes).
pub fn bmp(width: u32) -> Vec<u8> {
    let row = (width * 3).div_ceil(4) * 4;
    let size = 54 + row;
    let mut b = Vec::with_capacity(size as usize);
    b.extend_from_slice(b"BM");
    b.extend_from_slice(&size.to_le_bytes());
    b.extend_from_slice(&[0; 4]);
    b.extend_from_slice(&54u32.to_le_bytes());
    b.extend_from_slice(&40u32.to_le_bytes());
    b.extend_from_slice(&width.to_le_bytes());
    b.extend_from_slice(&1u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&24u16.to_le_bytes());
    b.extend_from_slice(&[0; 24]);
    let mut px = vec![0u8; row as usize];
    for x in 0..width as usize {
        px[x * 3..x * 3 + 3].copy_from_slice(&[200, 100, 50]);
    }
    b.extend_from_slice(&px);
    b
}

/// An uncompressed RGBA DDS of `width` x `width` pixels.
pub fn dds(width: u32) -> Vec<u8> {
    let payload = vec![128u8; (width * width * 4) as usize];
    synthetic::build_synthetic_dds_buffer(width, width, None, false, &payload)
}

/// A fresh install with one object texture folder `Sceneryobjects/Foo/texture`; returns the
/// install root and the texture folder.
pub fn install(name: &str) -> (PathBuf, PathBuf) {
    let base = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("texture_chain_{name}"));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("install");
    let tex = root.join("Sceneryobjects/Foo/texture");
    std::fs::create_dir_all(&tex).unwrap();
    (root, tex)
}

/// Loads `name` from `dirs` and returns the width of the picture (`None` when not found).
pub fn load_width(
    install: &OmsiInstall,
    cache: &mut ContentCache,
    name: &str,
    dirs: &[PathBuf],
) -> Option<u32> {
    let mut meshes = Assets::<Mesh>::default();
    let mut materials = Assets::<StandardMaterial>::default();
    let mut images = Assets::<Image>::default();
    let mut loader = ContentLoader {
        install,
        cache,
        meshes: &mut meshes,
        materials: &mut materials,
        glass_materials: None,
        images: &mut images,
    };
    let handle = loader.texture(name, dirs)?;
    images.get(&handle).map(Image::width)
}

pub fn write(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap();
}
