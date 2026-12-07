//! The `.x` palette of a file: the sub-meshes share one material list and `[matl]` overrides reach
//! the slot of their own sub-mesh only (M-0177 S9b; the tests of the records).

use super::*;

/// Two frames like `strschild_1.x`: a plate with `StrSchild_1.bmp` and a text quad with
/// `StrSchild_Text1.bmp`, each with its own one-entry material list.
pub(crate) const TWO_FRAME_SIGN: &[u8] = b"xof 0303txt 0032\n\
Frame Plate {\n\
  Mesh {\n\
    3; 0.0;0.0;0.0;, 1.0;0.0;0.0;, 0.0;1.0;0.0;;\n\
    1; 3; 0,1,2;;\n\
    MeshMaterialList { 1; 1; 0;\n\
      Material Mat1 { 1.0;1.0;1.0;1.0;; 0.0; 0.0;0.0;0.0;; 0.0;0.0;0.0;;\n\
        TextureFilename { \"StrSchild_1.bmp\"; } }\n\
    }\n\
  }\n\
}\n\
Frame Text {\n\
  Mesh {\n\
    3; 0.0;0.0;0.1;, 1.0;0.0;0.1;, 0.0;1.0;0.1;;\n\
    1; 3; 0,1,2;;\n\
    MeshMaterialList { 1; 1; 0;\n\
      Material Mat1 { 1.0;1.0;1.0;1.0;; 0.0; 0.0;0.0;0.0;; 0.0;0.0;0.0;;\n\
        TextureFilename { \"StrSchild_Text1.bmp\"; } }\n\
    }\n\
  }\n\
}\n";

#[test]
fn x_sub_meshes_share_the_file_wide_palette() {
    let models =
        parse_mesh_records(std::path::Path::new("strschild_1.x"), TWO_FRAME_SIGN).expect("parse");
    assert_eq!(models.len(), 2);
    for m in &models {
        let names: Vec<_> = m.materials.iter().map(|m| m.primary_texture()).collect();
        assert_eq!(
            names,
            vec![Some("StrSchild_1.bmp"), Some("StrSchild_Text1.bmp")]
        );
    }
    assert_eq!(models[0].face_materials, vec![0]);
    assert_eq!(models[1].face_materials, vec![1]);
}

#[test]
fn text_override_does_not_reach_the_plate() {
    let models =
        parse_mesh_records(std::path::Path::new("strschild_1.x"), TWO_FRAME_SIGN).expect("parse");
    let over = [crate::model::TextureOverride {
        clamp: false,
        slot: 0,
        texture: "StrSchild_Text1.bmp".into(),
        alpha: Some(2),
        alpha_variable: None,
        trans_map: None,
        image: None,
        light_map: None,
        free_texture: None,
        night_map: None,
        bump_map: None,
    }];
    let palette = &models[0].materials;
    assert!(crate::model::find_override(palette, 0, &over).is_none());
    assert!(crate::model::find_override(palette, 1, &over).is_some());
}

#[test]
fn equal_materials_of_two_sub_meshes_stay_two_slots() {
    let doubled = std::str::from_utf8(TWO_FRAME_SIGN)
        .expect("utf8")
        .replace("StrSchild_Text1.bmp", "StrSchild_1.bmp");
    let models =
        parse_mesh_records(std::path::Path::new("a.x"), doubled.as_bytes()).expect("parse");
    assert_eq!(models[0].materials.len(), 2);
    assert_eq!(models[1].face_materials, vec![1]);
    // `[matl] StrSchild_1.bmp 1` reaches the second sub-mesh only (occurrence 1).
    let over = [crate::model::TextureOverride {
        clamp: false,
        slot: 1,
        texture: "StrSchild_1.bmp".into(),
        alpha: Some(1),
        alpha_variable: None,
        trans_map: None,
        image: None,
        light_map: None,
        free_texture: None,
        night_map: None,
        bump_map: None,
    }];
    let palette = &models[0].materials;
    assert!(crate::model::find_override(palette, 0, &over).is_none());
    assert!(crate::model::find_override(palette, 1, &over).is_some());
}
