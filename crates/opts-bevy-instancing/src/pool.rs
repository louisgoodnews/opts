//! The asset pool of layer (a): one handle per distinct mesh and material content.

use std::collections::HashMap;

use opts_bevy_core::bevy::asset::{Assets, Handle};
use opts_bevy_core::bevy::mesh::Mesh;
use opts_bevy_core::bevy::pbr::StandardMaterial;

use super::{dedupe, material_key, mesh_key};

/// Counters of the pool.
#[derive(Debug, Clone, Copy, Default)]
pub struct PoolStats {
    /// Meshes requested / found equal to an earlier one.
    pub meshes: (usize, usize),
    /// Materials requested / found equal to an earlier one.
    pub materials: (usize, usize),
}

/// Hands out one handle per distinct mesh and material content (layer (a) of the prototype).
///
/// With [`dedupe`] off and sharing not switched on ([`AssetPool::set_sharing`]) every call adds a
/// new asset, as the loader did before.
#[derive(Default)]
pub struct AssetPool {
    meshes: HashMap<(u64, u64), Handle<Mesh>>,
    materials: HashMap<(u64, u64), Handle<StandardMaterial>>,
    /// Hit counters.
    pub stats: PoolStats,
    share: bool,
}

impl AssetPool {
    /// Shares handles by content even when `OPTS_INSTANCING` does not ask for it.
    pub fn set_sharing(&mut self, on: bool) {
        self.share = on;
    }

    /// Whether equal content shares one handle.
    #[must_use]
    pub fn shares(&self) -> bool {
        self.share || dedupe()
    }

    /// The shared handle of a mesh with this content (adds it on first sight).
    pub fn mesh(&mut self, store: &mut Assets<Mesh>, mesh: Mesh) -> Handle<Mesh> {
        self.stats.meshes.0 += 1;
        if !self.shares() {
            return store.add(mesh);
        }
        let key = mesh_key(&mesh);
        if let Some(h) = self.meshes.get(&key) {
            self.stats.meshes.1 += 1;
            return h.clone();
        }
        let h = store.add(mesh);
        self.meshes.insert(key, h.clone());
        h
    }

    /// The shared handle of a material with this content (adds it on first sight).
    pub fn material(
        &mut self,
        store: &mut Assets<StandardMaterial>,
        material: StandardMaterial,
    ) -> Handle<StandardMaterial> {
        self.stats.materials.0 += 1;
        if !self.shares() {
            return store.add(material);
        }
        let key = material_key(&material);
        if let Some(h) = self.materials.get(&key) {
            self.stats.materials.1 += 1;
            return h.clone();
        }
        let h = store.add(material);
        self.materials.insert(key, h.clone());
        h
    }
}
