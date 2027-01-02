//! The glass copies already made (OPTS-137): one per base material, reused.

use std::collections::HashMap;

use bevy::asset::{AssetId, Handle};
use bevy::pbr::StandardMaterial;

use super::GlassMaterial;

/// The glass copies already made, by the id of their standard base material and by the content
/// key of that material. A base that several parts share gets one copy. A base with its own id
/// but equal content (the loader without instancing adds a new asset per load) gets it too.
#[derive(Default, Debug)]
pub struct GlassCopyPool {
    by_base: HashMap<AssetId<StandardMaterial>, Handle<GlassMaterial>>,
    by_content: HashMap<(u64, u64), Handle<GlassMaterial>>,
}

impl GlassCopyPool {
    /// The copy of `base`: the pooled one, or the one `make` builds (and pools) when there is none.
    /// `content` is asked only for a base that is not pooled yet, so it reads a material no run
    /// time system has changed. `None` from `content` or `make` pools nothing.
    pub fn get_or_add(
        &mut self,
        base: AssetId<StandardMaterial>,
        content: impl FnOnce() -> Option<(u64, u64)>,
        make: impl FnOnce() -> Option<Handle<GlassMaterial>>,
    ) -> Option<Handle<GlassMaterial>> {
        if let Some(copy) = self.by_base.get(&base) {
            return Some(copy.clone());
        }
        let key = content()?;
        let copy = match self.by_content.get(&key) {
            Some(copy) => copy.clone(),
            None => {
                let copy = make()?;
                self.by_content.insert(key, copy.clone());
                copy
            }
        };
        self.by_base.insert(base, copy.clone());
        Some(copy)
    }

    /// How many copies are pooled.
    pub fn len(&self) -> usize {
        self.by_content.len()
    }

    /// Whether no copy is pooled.
    pub fn is_empty(&self) -> bool {
        self.by_content.is_empty()
    }
}
