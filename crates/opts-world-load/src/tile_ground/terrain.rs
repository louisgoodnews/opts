//! The terrain stage of a tile: reads its height grid and ground material, then carves the grid
//! under the drawn ground and meshes it.

use std::sync::Arc;

use opts_bevy::bevy::prelude::*;
use opts_bevy::ground_material::GroundMaterial;
use opts_bevy::terrain::{build_cut_terrain_mesh_with, build_terrain_mesh_with};
use opts_bevy::{carve_terrain, terrain_material, ContentLoader, TerrainCut, TileTerrain};
use opts_core::formats::map::MapTerrain;

use super::super::ground::compose_tile_material;
use super::super::{WorldLoadJob, WorldStats};
use super::border_normals::{beyond_of, stitch_built_tile, TerrainRecord};
use super::surfaces::neighbourhood_ground;

/// What the first part of the terrain stage reads: the height grid and the tile's ground
/// painting.
pub(in super::super) struct TerrainInput {
    terrain: MapTerrain,
    tile_material: Option<Handle<GroundMaterial>>,
}

/// Terrain stage, part 1: reads the height grid and composes the tile's ground material (the
/// per-layer alpha masks: road markings, pavements, paths). `None` when the tile has no readable
/// grid.
pub(in super::super) fn load_terrain(
    job: &mut WorldLoadJob,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
    ground_materials: Option<&mut Assets<GroundMaterial>>,
    key: (i32, i32),
) -> Option<TerrainInput> {
    let terrain_rel = format!("{}.terrain", job.tile_files[&key]);
    let t_read = opts_logging::stream_trace::span("terrain.read");
    let terrain: Option<MapTerrain> = job
        .install
        .find_in(&job.config.map_dir, &terrain_rel)
        .inspect(|p| {
            job.loading_deps
                .insert(opts_bevy::hot_reload::cache::normalize(p));
        })
        .and_then(|p| match std::fs::read(&p).map(|b| MapTerrain::parse(&b)) {
            Ok(Ok(t)) => Some(t),
            Ok(Err(e)) => {
                tracing::error!(at = %opts_bevy::position_tag(), path = %p.display(), "terrain parse failed: {e}");
                None
            }
            Err(e) => {
                tracing::error!(at = %opts_bevy::position_tag(), path = %p.display(), "terrain read failed: {e}");
                None
            }
        });
    drop(t_read);
    let terrain = terrain?;
    let _t_mat = opts_logging::stream_trace::span("terrain.material");
    if job.ground_material.is_none() {
        let tex = job
            .manifest
            .ground_textures
            .first()
            .map(|g| g.ground_texture.clone());
        let dirs = vec![
            job.config.map_dir.clone(),
            job.config.map_dir.join("texture"),
        ];
        let handle = tex.and_then(|name| {
            let mut loader = ContentLoader {
                install: &job.install,
                cache: &mut job.cache,
                meshes,
                materials,
                glass_materials: None,
                images,
            };
            loader.texture(&name, &dirs)
        });
        job.ground_material = Some(materials.add(terrain_material(handle)));
    }
    let tile_material = ground_materials
        .and_then(|gm| compose_tile_material(job, key, images, materials, meshes, gm));
    Some(TerrainInput {
        terrain,
        tile_material,
    })
}

/// Terrain stage, part 3: carves the grid under the drawn ground and spawns the ground mesh
/// (`docs/src/architecture/terrain-carving.md`). Returns the carved grid: the ground every object,
/// lane and vehicle stands on.
pub(in super::super) fn spawn_terrain(
    job: &mut WorldLoadJob,
    stats: &mut WorldStats,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    input: Option<TerrainInput>,
    (key, origin): ((i32, i32), (f32, f32)),
    children: &mut Vec<Entity>,
) -> Option<TileTerrain> {
    let Some(TerrainInput {
        terrain: t,
        tile_material,
    }) = input
    else {
        tracing::warn!(tile = ?key, "tile has no readable .terrain grid; objects use z as absolute height");
        return None;
    };
    let cell = job.terrain_cell(key.1);
    let t_surf = opts_logging::stream_trace::span("terrain.surfaces");
    let surfaces = neighbourhood_ground(job, key, false);
    let strips = TerrainCut::new(neighbourhood_ground(job, key, true), surfaces.clone(), cell);
    drop(t_surf);
    let t_carve = opts_logging::stream_trace::span("terrain.carve");
    let (carved, carve) = carve_terrain(
        &TileTerrain::new(opts_importer::map_terrain::terrain_from_parsed(&t), cell),
        &surfaces,
    );
    drop(t_carve);
    tracing::debug!(
        tile = ?key,
        triangles = surfaces.len(),
        lowered = carve.lowered,
        guarded = carve.guarded,
        aligned = strips.len(),
        "terrain carved"
    );
    let t_mesh = opts_logging::stream_trace::span("terrain.mesh");
    let uv_per_tile = tile_material.is_some();
    let beyond = beyond_of(job, key, carved.grid.grid_cells as usize);
    let mesh = if strips.is_empty() {
        build_terrain_mesh_with(&carved.grid, origin, cell, uv_per_tile, &beyond)
    } else {
        build_cut_terrain_mesh_with(&carved.grid, origin, cell, uv_per_tile, &strips, &beyond)
    };
    let vertices = mesh.count_vertices();
    let handle = meshes.add(mesh);
    let record = TerrainRecord {
        mesh: handle.clone(),
        grid: Arc::new(carved.grid.clone()),
        cell,
    };
    stitch_built_tile(job, meshes, key, record);
    let carved = carved.with_cut(strips);
    drop(t_mesh);
    stats.scene_vertices += vertices;
    let name = Name::new(format!("Terrain_{}_{}", key.0, key.1));
    children.push(match tile_material {
        Some(material) => commands
            .spawn(((Mesh3d(handle), MeshMaterial3d(material)), name))
            .id(),
        None => commands
            .spawn((
                (
                    Mesh3d(handle),
                    MeshMaterial3d(job.ground_material.clone().unwrap_or_default()),
                ),
                name,
            ))
            .id(),
    });
    Some(carved)
}
