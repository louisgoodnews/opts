//! OPTS-132: the occlusion-override copies of window glass, built as the loader makes the parts.

use super::*;

impl ContentLoader<'_> {
    /// Named glass (a window texture such as `fenster.tga`) is glass without a transmap split:
    /// it gets its occlusion-override copy here (OPTS-132).
    pub(super) fn with_glass_copy(&mut self, mut part: ModelPart) -> ModelPart {
        let base = part.material.clone();
        part.glass_ext = self.glass_copy_of(&base, &part);
        part
    }

    /// OPTS-132: builds the occlusion-override copy of the glass registered for `base`, in the
    /// glass store, and records it in the registry so the look follows the setting. `None` when
    /// the loader has no glass store, when `base` is not glass, or when the part is edited at
    /// run time (alpha, light map, free texture, rendered text): those systems find the standard
    /// handle only, so a copy would miss their changes (a documented gap).
    pub(super) fn glass_copy_of(
        &mut self,
        base: &Handle<StandardMaterial>,
        part: &ModelPart,
    ) -> Option<Handle<crate::glass::ext::GlassMaterial>> {
        if is_runtime_edited(part)
            || crate::glass::surface_kind(base.id()) != Some(crate::glass::SurfaceKind::Glass)
        {
            return None;
        }
        let materials = &*self.materials;
        let store = self.glass_materials.as_deref_mut();
        let copy = self.cache.glass_copies.get_or_add(
            base.id(),
            || materials.get(base).map(crate::instancing::material_key),
            || {
                let standard = materials.get(base)?.clone();
                let extension = crate::glass::ext::GlassExtension {
                    emissive: standard.emissive_texture.clone(),
                    ..Default::default()
                };
                Some(store?.add(bevy::pbr::ExtendedMaterial {
                    base: standard,
                    extension,
                }))
            },
        )?;
        // Every base keeps the link, so the look follows whichever of them is still loaded.
        crate::glass::register_extension(base.id(), copy.id());
        Some(copy)
    }
}

/// Whether run-time systems edit `part`, so it keeps the standard material (OPTS-132, OPTS-142). A
/// light-mapped part is not among them: its light map is carried by the extension and driven
/// there. Alpha, free-texture and rendered-text parts are.
pub(super) fn is_runtime_edited(part: &ModelPart) -> bool {
    part.alpha_variable.is_some() || part.free_texture.is_some() || part.image.is_some()
}

#[cfg(test)]
#[path = "glass_copy/tests/unit.rs"]
mod tests;
