//! Field-by-field parity of the data records (tree, bounding box, attachments, text textures,
//! change-the-colour picker, mesh overrides) with the parser's values (M-0177 S9e2).

use super::*;
use glam::Vec3;
use opts_model::{AttachmentRecord, BoundingBoxRecord, CtcRecord, TextTextureRecord, TreeRecord};
use opts_omsi::formats::scenery::sco::ScoAttachment;
use opts_omsi::formats::scenery::{
    SceneryObject, ScoBoundingBox, ScoCtc, ScoMesh, ScoTextTexture, ScoTree,
};

/// An object with every data field set to a value that differs from the defaults.
fn full_object() -> SceneryObject {
    let mut mesh = ScoMesh::new("sign.o3d");
    mesh.cast_shadow = Some(false);
    mesh.text_texture_indices = vec![2, 0];
    SceneryObject {
        tree: Some(ScoTree {
            texture: "leaf.tga".into(),
            min_height: 12.5,
            max_height: 30.0,
            min_width_ratio: 0.4,
            max_width_ratio: 0.9,
        }),
        bounding_box: Some(ScoBoundingBox {
            half_extents: Vec3::new(1.0, 2.5, 3.0),
            center: Vec3::new(-0.5, 0.25, 4.0),
        }),
        attachments: vec![ScoAttachment {
            translation: Vec3::new(0.1, 0.2, 1.4),
            rotation_deg: Vec3::new(0.0, 90.0, -15.0),
        }],
        switch_positions: 3,
        text_textures: vec![ScoTextTexture {
            string_index: 4,
            string_var: Some("DFI_Spalte_Linie1".into()),
            font_name: "Arial".into(),
            width: 256,
            height: 64,
            color_mode: 1,
            text_color: [10, 200, 255],
            orientation: 2,
        }],
        ctc: Some(ScoCtc {
            var_name: "livery".into(),
            texture_dir: "ctc\\blue".into(),
            default_index: 2,
        }),
        ctc_textures: vec![("Blue".into(), "blue.bmp".into())],
        meshes: vec![mesh],
        ..SceneryObject::default()
    }
}

#[test]
fn the_tree_copies_every_field_of_the_parser() {
    let r = scenery_from_object(&full_object());
    assert_eq!(
        r.tree,
        Some(TreeRecord {
            texture: "leaf.tga".into(),
            min_height: 12.5,
            max_height: 30.0,
            min_width_ratio: 0.4,
            max_width_ratio: 0.9,
        })
    );
    assert_eq!(r.tree_texture.as_deref(), Some("leaf.tga"));
}

#[test]
fn the_bounding_box_and_attachments_copy_their_arrays() {
    let r = scenery_from_object(&full_object());
    assert_eq!(
        r.bounding_box,
        Some(BoundingBoxRecord {
            half_extents: [1.0, 2.5, 3.0],
            center: [-0.5, 0.25, 4.0],
        })
    );
    assert_eq!(
        r.attachments,
        vec![AttachmentRecord {
            translation: [0.1, 0.2, 1.4],
            rotation_deg: [0.0, 90.0, -15.0],
        }]
    );
}

#[test]
fn switch_positions_text_textures_and_ctc_copy_every_field() {
    let r = scenery_from_object(&full_object());
    assert_eq!(r.switch_positions, 3);
    assert_eq!(
        r.text_textures,
        vec![TextTextureRecord {
            string_index: 4,
            string_var: Some("DFI_Spalte_Linie1".into()),
            font_name: "Arial".into(),
            width: 256,
            height: 64,
            color_mode: 1,
            text_color: [10, 200, 255],
            orientation: 2,
        }]
    );
    assert_eq!(
        r.ctc,
        Some(CtcRecord {
            var_name: "livery".into(),
            texture_dir: "ctc\\blue".into(),
            default_index: 2,
        })
    );
    assert_eq!(
        r.ctc_textures,
        vec![("Blue".to_string(), "blue.bmp".to_string())]
    );
}

#[test]
fn a_mesh_copies_its_shadow_flag_and_text_texture_slots() {
    let r = scenery_from_object(&full_object());
    assert_eq!(r.meshes[0].cast_shadow, Some(false));
    assert_eq!(r.meshes[0].text_texture_indices, vec![2, 0]);
}

#[test]
fn an_object_without_data_fields_copies_empty_values() {
    let r = scenery_from_object(&SceneryObject::default());
    assert_eq!(r.tree, None);
    assert_eq!(r.bounding_box, None);
    assert!(r.attachments.is_empty());
    assert_eq!(r.switch_positions, 0);
    assert!(r.text_textures.is_empty());
    assert_eq!(r.ctc, None);
    assert!(r.ctc_textures.is_empty());
}
