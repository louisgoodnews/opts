//! Binding a material's `[matl_bumpmap]` texture as its normal map (OPTS-101).

use std::path::PathBuf;

use super::super::cache::ContentLoader;

impl ContentLoader<'_> {
    /// Binds a `[matl_bumpmap]` texture as the material's normal map. The name goes through
    /// [`ContentLoader::texture`], so it falls back and is reported like any other texture: a
    /// dangling name is logged once and the material keeps no normal map (never a panic).
    pub fn apply_bump_map(
        &mut self,
        material: &mut bevy::pbr::StandardMaterial,
        bump: Option<&str>,
        dirs: &[PathBuf],
    ) {
        let Some(name) = bump else { return };
        if let Some(h) = self.texture(name, dirs) {
            material.normal_map_texture = Some(h);
        }
    }
}
