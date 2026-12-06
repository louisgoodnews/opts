//! Field checks of a mesh and its materials, animations and lights against the parser.

use opts_model::model_cfg::{ModelAnimRecord, ModelMaterialRecord, ModelMeshRecord};
use opts_omsi::formats::vehicles::model::{ModelAnim, ModelMaterial, ModelMesh};

/// Every field of a mesh record equals the parser's mesh.
pub(super) fn same_mesh(g: &ModelMeshRecord, w: &ModelMesh) {
    assert_eq!(g.path, w.path);
    assert_eq!(g.viewpoint.raw(), w.viewpoint.raw());
    assert_eq!(g.illumination_interior, w.illumination_interior);
    assert_eq!(g.mouseevent, w.mouseevent);
    assert_eq!(g.mesh_ident, w.mesh_ident);
    assert_eq!(g.animparent, w.animparent);
    assert_eq!(g.smoothskin, w.smoothskin);
    assert_eq!(g.isshadow, w.isshadow);
    assert_eq!(g.unknown_fields, w.unknown_fields);
    assert_eq!(g.visibility.len(), w.visibility.len());
    for (a, b) in g.visibility.iter().zip(&w.visibility) {
        assert_eq!(
            (&a.variable, a.expected_value),
            (&b.variable, b.expected_value)
        );
    }
    assert_eq!(g.bones.len(), w.bones.len());
    for (a, b) in g.bones.iter().zip(&w.bones) {
        assert_eq!((&a.name, a.index), (&b.name, b.index));
    }
    assert_eq!(g.anims.len(), w.anims.len());
    for (a, b) in g.anims.iter().zip(&w.anims) {
        same_anim(a, b);
    }
    assert_eq!(g.materials.len(), w.materials.len());
    for (a, b) in g.materials.iter().zip(&w.materials) {
        same_material(a, b);
    }
    assert_eq!(g.interior_lights.len(), w.interior_lights.len());
    for (a, b) in g.interior_lights.iter().zip(&w.interior_lights) {
        assert_eq!(
            (&a.variable, a.range, a.color_rgb),
            (&b.variable, b.range, b.color_rgb)
        );
        assert_eq!(a.pos, b.pos.to_array());
    }
    assert_eq!(g.spotlights.len(), w.spotlights.len());
    for (a, b) in g.spotlights.iter().zip(&w.spotlights) {
        assert_eq!(a.pos, b.pos.to_array());
        assert_eq!(a.dir, b.dir.to_array());
        assert_eq!((a.color_rgb, a.range), (b.color_rgb, b.range));
        assert_eq!((a.inner_cone, a.outer_cone), (b.inner_cone, b.outer_cone));
    }
}

fn same_anim(a: &ModelAnimRecord, b: &ModelAnim) {
    assert_eq!(a.origin_trans, b.origin_trans.map(|v| v.to_array()));
    assert_eq!(a.origin_rot, b.origin_rot.to_array());
    assert_eq!(a.origin_from_mesh, b.origin_from_mesh);
    assert_eq!(
        a.anim_rot.as_ref().map(|x| (&x.variable, x.factor)),
        b.anim_rot.as_ref().map(|x| (&x.variable, x.factor))
    );
    assert_eq!(
        a.anim_trans.as_ref().map(|x| (&x.variable, x.factor)),
        b.anim_trans.as_ref().map(|x| (&x.variable, x.factor))
    );
    assert_eq!(
        (a.delay, a.maxspeed, a.offset),
        (b.delay, b.maxspeed, b.offset)
    );
    assert_eq!(a.anim_val, b.anim_val);
    assert_eq!(a.anim_maxval, b.anim_maxval);
    assert_eq!(a.unknown_properties, b.unknown_properties);
}

fn same_material(a: &ModelMaterialRecord, b: &ModelMaterial) {
    assert_eq!(a.texture, b.texture);
    assert_eq!(a.slot_index, b.slot_index);
    assert_eq!(a.alpha_mode, b.alpha_mode);
    assert_eq!(a.alpha_scale_var, b.alpha_scale_var);
    assert_eq!(a.tex_coord_trans_y_var, b.tex_coord_trans_y_var);
    assert_eq!(
        a.env_map.as_ref().map(|x| (&x.texture, x.factor)),
        b.env_map.as_ref().map(|x| (&x.texture, x.factor))
    );
    assert_eq!(a.env_map_mask, b.env_map_mask);
    assert_eq!(
        a.light_map.as_ref().map(|x| (&x.texture, &x.variable)),
        b.light_map.as_ref().map(|x| (&x.texture, &x.variable))
    );
    assert_eq!(a.night_map, b.night_map);
    assert_eq!(
        a.bump_map.as_ref().map(|x| (&x.texture, x.factor)),
        b.bump_map.as_ref().map(|x| (&x.texture, x.factor))
    );
    assert_eq!(a.trans_map, b.trans_map);
    assert_eq!(a.text_texture_index, b.text_texture_index);
    assert_eq!(a.script_texture_index, b.script_texture_index);
    assert_eq!(
        a.free_tex.as_ref().map(|x| (&x.texture, &x.variable)),
        b.free_tex.as_ref().map(|x| (&x.texture, &x.variable))
    );
    assert_eq!(a.texture_changes.len(), b.texture_changes.len());
    for (x, y) in a.texture_changes.iter().zip(&b.texture_changes) {
        assert_eq!(
            (&x.texture, x.index, &x.variable),
            (&y.texture, y.index, &y.variable)
        );
    }
    assert_eq!(a.no_z_write, b.no_z_write);
    assert_eq!(a.no_z_check, b.no_z_check);
    assert_eq!(a.clamp_addressing, b.clamp_addressing);
    assert_eq!(a.unknown_modifiers, b.unknown_modifiers);
}
