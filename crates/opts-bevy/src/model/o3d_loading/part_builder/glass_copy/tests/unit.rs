//! Unit tests of `opts-bevy/src/model/o3d_loading/part_builder/glass_copy.rs`.

use super::*;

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
