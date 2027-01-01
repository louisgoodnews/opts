//! Allocations of one bake, counted with `stats_alloc` (OPTS-162, decision 0075).
//!
//! This file is its own test binary, so the counting global allocator below affects this test
//! and no other. Setup (the synthetic parts, the commands queue) runs outside the counted
//! regions. A warm-up bake runs first, so one-time costs are not counted.

use std::alloc::System;

use opts_bevy_core::bevy::asset::{Assets, Handle, RenderAssetUsages};
use opts_bevy_core::bevy::ecs::system::{Commands, SystemState};
use opts_bevy_core::bevy::ecs::world::World;
use opts_bevy_core::bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use opts_bevy_core::bevy::pbr::StandardMaterial;
use opts_bevy_core::bevy::transform::components::Transform;
use opts_bevy_instancing::StaticMerger;
use stats_alloc::{Region, Stats, StatsAlloc, INSTRUMENTED_SYSTEM};

#[global_allocator]
static GLOBAL: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

/// Distinct materials; parts cycle through them.
const MATERIALS: usize = 8;
/// Side of the square the parts are spread over, in metres (8 × 8 merge cells of 64 m).
const AREA_M: usize = 512;

/// A unit quad with positions, normals, uv0 and u32 indices: the layout the merger bakes.
fn quad() -> Mesh {
    let mut m = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    m.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
    );
    m.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4]);
    m.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
    );
    m.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));
    m
}

/// Bakes `parts` placements of the quad, spread over the area, each with one of the materials.
fn fill(
    merger: &mut StaticMerger,
    mesh: &Mesh,
    materials: &[Handle<StandardMaterial>],
    parts: usize,
) {
    for i in 0..parts {
        let x = (i * 37 % AREA_M) as f32;
        let z = (i * 91 % AREA_M) as f32;
        let xf = Transform::from_xyz(x, 0.0, z);
        merger.bake(mesh, &materials[i % materials.len()], &xf);
    }
}

/// Counts for one bake: the parts (`bake`) and the flush (`flush`), plus the entities spawned.
struct BakeCounts {
    parts: Stats,
    flush: Stats,
    entities: usize,
}

/// One bake of `parts` parts. Only `bake` and `flush` are inside the counted regions.
fn bake_once(parts: usize) -> BakeCounts {
    let mesh = quad();
    let mut materials = Assets::<StandardMaterial>::default();
    let handles: Vec<_> = (0..MATERIALS)
        .map(|_| materials.add(StandardMaterial::default()))
        .collect();
    let mut meshes = Assets::<Mesh>::default();
    let mut merger = StaticMerger::default();
    let mut world = World::new();
    let mut state: SystemState<Commands> = SystemState::new(&mut world);
    let mut commands = state.get_mut(&mut world).expect("commands");

    let region = Region::new(GLOBAL);
    fill(&mut merger, &mesh, &handles, parts);
    let parts_counts = region.change();

    let region = Region::new(GLOBAL);
    let out = merger.flush(&mut commands, &mut meshes);
    let flush_counts = region.change();

    state.apply(&mut world);
    BakeCounts {
        parts: parts_counts,
        flush: flush_counts,
        entities: out.len(),
    }
}

#[test]
fn bake_allocations_at_three_sizes() {
    // Warm-up: first-call costs stay out of the counts below.
    let _ = bake_once(100);
    for parts in [100, 1_000, 10_000] {
        let c = bake_once(parts);
        eprintln!(
            "bake parts={parts} entities={} | parts: allocs={} reallocs={} bytes={} | flush: allocs={} reallocs={} bytes={}",
            c.entities,
            c.parts.allocations,
            c.parts.reallocations,
            c.parts.bytes_allocated,
            c.flush.allocations,
            c.flush.reallocations,
            c.flush.bytes_allocated,
        );
        assert!(
            (1..=MATERIALS * 64).contains(&c.entities),
            "one merged entity per (material, cell) pair that holds parts"
        );
        assert!(c.flush.allocations > 0, "flush allocates the merged meshes");
    }
}
