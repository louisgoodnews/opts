//! ISS-132: the occlusion-override copies of window glass, built as the loader makes the parts.

use super::*;

impl ContentLoader<'_> {
    /// Named glass (a window texture such as `fenster.tga`) is glass without a transmap split:
    /// it gets its occlusion-override copy here (ISS-132).
    pub(super) fn with_glass_copy(&mut self, mut part: ModelPart) -> ModelPart {
        let base = part.material.clone();
        part.glass_ext = self.glass_copy_of(&base, &part);
        part
    }

    /// ISS-132: builds the occlusion-override copy of the glass registered for `base`, in the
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
        self.cache.glass_copies.get_or_add(base.id(), || {
            let standard = self.materials.get(base)?.clone();
            let store = self.glass_materials.as_deref_mut()?;
            let extension = crate::glass::ext::GlassExtension {
                emissive: standard.emissive_texture.clone(),
                ..Default::default()
            };
            let handle = store.add(bevy::pbr::ExtendedMaterial {
                base: standard,
                extension,
            });
            crate::glass::register_extension(base.id(), handle.id());
            Some(handle)
        })
    }
}

/// Whether run-time systems edit `part`, so it keeps the standard material (ISS-132, ISS-142). A
/// light-mapped part is not among them: its light map is carried by the extension and driven
/// there. Alpha, free-texture and rendered-text parts are.
pub(super) fn is_runtime_edited(part: &ModelPart) -> bool {
    part.alpha_variable.is_some() || part.free_texture.is_some() || part.image.is_some()
}

#[cfg(test)]
mod tests {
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
}
