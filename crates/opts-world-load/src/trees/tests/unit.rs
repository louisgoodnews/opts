//! Tests of the foliage rule and the mesh-tree test.

use opts_model::{MaterialRef, MeshRef, SceneryRecord};
use opts_tree_foliage::{is_foliage_texture, is_mesh_tree};

#[test]
fn foliage_textures_are_told_from_look_alikes() {
    for name in [
        "Laub_01.tga",
        "tree_medium_07_leaves.dds",
        "Tannen.bmp",
        "Kastanienbaum.tga",
        "Birken2.dds",
        "Ziergras.tga",
        "Blätter.bmp",
        "hedge.tga",
    ] {
        assert!(is_foliage_texture(name), "{name}");
    }
    for name in [
        "SK_Bushokje.tga",
        "Lichtentanne_Gelaender.bmp",
        "Verkehrszeichen.tga",
        "Bark01.dds",
        "Glas.tga",
        "Oaktown_Sign.bmp",
        "Uhr_Zifferblatt.tga",
    ] {
        assert!(!is_foliage_texture(name), "{name}");
    }
}

fn object(materials: &[(&str, Option<u32>)]) -> SceneryRecord {
    let mut sco = SceneryRecord::default();
    let mut mesh = MeshRef {
        file: "tree.o3d".into(),
        ..MeshRef::default()
    };
    for (i, (tex, alpha)) in materials.iter().enumerate() {
        mesh.materials.push(MaterialRef {
            texture: (*tex).into(),
            material_index: i,
            alpha_mode: *alpha,
            ..MaterialRef::default()
        });
    }
    sco.meshes.push(mesh);
    sco
}

#[test]
fn an_object_is_a_tree_when_all_its_cut_outs_are_foliage() {
    assert!(is_mesh_tree(&object(&[
        ("Bark10.png", None),
        ("Branch10.png", Some(1))
    ])));
    assert!(!is_mesh_tree(&object(&[
        ("Wand.tga", None),
        ("busch_alpha.png", Some(1)),
        ("Fenster.tga", Some(2)),
    ])));
    assert!(
        !is_mesh_tree(&object(&[("Branch10.png", None)])),
        "opaque: no foliage"
    );
}
