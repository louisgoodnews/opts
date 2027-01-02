//! Unit tests of `opts-bevy/src/model/o3d_loading/part_builder/glass_copy.rs`.

use super::*;
use crate::glass::ext::GlassMaterial;
use crate::install::OmsiInstall;
use crate::model::ContentCache;
use bevy::prelude::*;

/// A part with no run-time binding, as the loader builds a plain window pane.
fn plain() -> ModelPart {
    ModelPart {
        mesh: Handle::default(),
        material: Handle::default(),
        vertices: 0,
        light_variable: None,
        alpha_variable: None,
        image: None,
        free_texture: None,
        pivot: None,
        glass_ext: None,
    }
}

#[test]
fn a_plain_part_is_not_runtime_edited() {
    assert!(!is_runtime_edited(&plain()));
}

#[test]
fn an_alpha_bound_part_is_runtime_edited() {
    let part = ModelPart {
        alpha_variable: Some("alphascale".into()),
        ..plain()
    };
    assert!(is_runtime_edited(&part));
}

#[test]
fn a_free_texture_part_is_runtime_edited() {
    let part = ModelPart {
        free_texture: Some(("texname".into(), None)),
        ..plain()
    };
    assert!(is_runtime_edited(&part));
}

#[test]
fn a_rendered_text_part_is_runtime_edited() {
    let part = ModelPart {
        image: Some(Handle::default()),
        ..plain()
    };
    assert!(is_runtime_edited(&part));
}

#[test]
fn a_light_mapped_part_is_not_runtime_edited() {
    let part = ModelPart {
        light_variable: Some("lightmap".into()),
        ..plain()
    };
    assert!(!is_runtime_edited(&part));
}

/// The asset stores a loader borrows, for the loader-path tests below.
#[derive(Default)]
struct Stores {
    cache: ContentCache,
    meshes: Assets<Mesh>,
    materials: Assets<StandardMaterial>,
    glass: Assets<GlassMaterial>,
    images: Assets<Image>,
}

impl Stores {
    /// A blended window material noted under `texture`, added without the instancing pool, as the
    /// loader does with `OPTS_INSTANCING` unset: every call has a new asset id.
    fn pane(&mut self, texture: &str) -> Handle<StandardMaterial> {
        let material = StandardMaterial {
            alpha_mode: AlphaMode::Blend,
            base_color: Color::srgba(0.8, 0.9, 1.0, 0.4),
            ..Default::default()
        };
        let handle = crate::glass::unique_material(&mut self.materials, material.clone());
        crate::glass::note_surface(&handle, Some(texture), &material, false);
        handle
    }

    /// `glass_copy_of` for a plain part of `base`, through a loader over these stores.
    fn copy_of(&mut self, base: &Handle<StandardMaterial>) -> Option<Handle<GlassMaterial>> {
        let install = OmsiInstall::new("no-such-install");
        let mut loader = ContentLoader {
            install: &install,
            cache: &mut self.cache,
            meshes: &mut self.meshes,
            materials: &mut self.materials,
            glass_materials: Some(&mut self.glass),
            images: &mut self.images,
        };
        loader.glass_copy_of(base, &plain())
    }
}

#[test]
fn equal_bases_with_their_own_ids_share_one_copy() {
    let mut stores = Stores::default();
    let first = stores.pane("fenster.tga");
    let second = stores.pane("fenster.tga");
    assert_ne!(first.id(), second.id(), "the instancing-off path");
    let a = stores.copy_of(&first).expect("first copy");
    let b = stores.copy_of(&second).expect("second copy");
    assert_eq!(a, b, "a reload of equal content must not add a copy");
    assert_eq!(stores.glass.len(), 1);
}

#[test]
fn a_mirror_pane_keeps_its_own_material() {
    let mut stores = Stores::default();
    let mirror = stores.pane("reflexion0.bmp");
    assert!(stores.copy_of(&mirror).is_none());
    assert!(stores.glass.is_empty());
}
