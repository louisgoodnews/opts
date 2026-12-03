//! `[tree]` billboards, and the objects that model a tree as a mesh (M-0144 phase C).

use std::path::Path;

use opts_bevy::bevy::prelude::*;
use opts_bevy::coords::{omsi_euler_to_bevy_quat, omsi_to_bevy_pos};
use opts_bevy::{tree_billboard_material, tree_billboard_mesh, ContentLoader, TileTerrain};
use opts_core::formats::map::MapObjectInstance;
use opts_core::formats::scenery::ScoTree;

use opts_tree_foliage as foliage;

pub(super) use foliage::is_mesh_tree;

#[cfg(test)]
mod tests;

/// Asset stores the loading systems write to (grouped to stay within Bevy's parameter limit).
use super::{WorldLoadJob, WorldStats};

/// Spawns a `[tree]` billboard. The instance's string variables carry
/// `[texture, height, width/height ratio]`; the `.sco` ranges are the fallback.
pub(super) fn spawn_tree(
    (job, stats, commands): (&mut WorldLoadJob, &mut WorldStats, &mut Commands),
    (meshes, materials, images): (
        &mut Assets<Mesh>,
        &mut Assets<StandardMaterial>,
        &mut Assets<Image>,
    ),
    (tree, obj, origin, terrain): (
        &ScoTree,
        &MapObjectInstance,
        (f32, f32),
        Option<&TileTerrain>,
    ),
) -> Option<Entity> {
    let var = |i: usize| {
        obj.string_vars
            .get(i)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
    };
    let texture = var(0).unwrap_or(&tree.texture).to_string();
    let height = var(1)
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or((tree.min_height + tree.max_height) * 0.5);
    let ratio = var(2)
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or((tree.min_width_ratio + tree.max_width_ratio) * 0.5);

    let sco_dir = job
        .install
        .find_file(&obj.sco_file)
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_default();
    let dirs = vec![sco_dir.join("texture"), job.config.map_dir.join("texture")];
    let handle = {
        let mut loader = ContentLoader {
            install: &job.install,
            cache: &mut job.cache,
            meshes,
            materials,
            glass_materials: None,
            images,
        };
        loader.texture(&texture, &dirs)
    };
    let Some(handle) = handle else {
        stats.objects_failed += 1;
        return None;
    };

    let ground = terrain.map_or(0.0, |t| t.height(obj.position.x, obj.position.y));
    let world = Vec3::new(
        origin.0 + obj.position.x,
        origin.1 + obj.position.y,
        ground + obj.position.z,
    );
    let mesh = tree_billboard_mesh(height, height * ratio);
    stats.scene_vertices += mesh.count_vertices();
    let material = job
        .cache
        .pool
        .material(materials, tree_billboard_material(handle));
    let transform = Transform::from_translation(omsi_to_bevy_pos(world))
        .with_rotation(omsi_euler_to_bevy_quat(-obj.heading_deg, 0.0, 0.0));
    // Not baked into a tile's merged mesh (`OPTS_INSTANCING=merge`) since trees move in the wind
    // (M-0144): each billboard stays its own entity.
    let id = commands
        .spawn((
            (
                Mesh3d(job.cache.pool.mesh(meshes, mesh)),
                MeshMaterial3d(material),
                transform,
            ),
            // Moves in the wind once `TreeWindPlugin` gives it the tree material (M-0144).
            opts_bevy::tree_wind::WindTree,
            Name::new(format!("Tree_{}", obj.id_code)),
        ))
        .id();
    stats.trees_loaded += 1;
    stats.objects_loaded += 1;
    Some(id)
}
