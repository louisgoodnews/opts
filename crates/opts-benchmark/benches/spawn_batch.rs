//! Criterion benchmark of the World apply cost of tile spawns (OPTS-242, desk note OPTS-170 §4).
//!
//! 1,000 parent entities, each with three part entities (`PartOf` points at the parent). Two
//! arms, both timed over the World apply only (the bundle values are built inside the measured
//! closure for both arms, so the difference is the spawn path):
//!
//! - `spawn_per_part`: `World::spawn` once per parent, then once per part, parents first.
//! - `spawn_batch`: `World::spawn_batch` for the parents (collected to `Entity` ids), then
//!   `World::spawn_batch` for the 3,000 parts, parents first.
//!
//! `PartOf` is a plain component, not a `ChildOf` relationship, so relationship hooks are not
//! in the measurement (see the OPTS-242 note for this deviation).
//!
//! The component fields are written, never read: the bench measures storage cost only.
//!
//! Run with `cargo bench -p opts-benchmark --bench spawn_batch`.

use std::hint::black_box;

use bevy_ecs::prelude::*;
use criterion::{criterion_group, criterion_main, BatchSize, Criterion, Throughput};

/// Parent entities per iteration; the ticket's unit is apply time per 1,000 entities.
const PARENTS: usize = 1_000;
/// Part entities per parent (three parts each).
const PARTS_PER_PARENT: usize = 3;

/// Tile element marker and identifier of a parent.
#[allow(dead_code)]
#[derive(Component, Clone, Copy)]
struct TileElement(u32);

/// Link from a part to its parent entity.
#[allow(dead_code)]
#[derive(Component, Clone, Copy)]
struct PartOf(Entity);

/// Which of the three parts this is.
#[allow(dead_code)]
#[derive(Component, Clone, Copy)]
struct PartSlot(u8);

/// Mesh and material handles of a part.
#[allow(dead_code)]
#[derive(Component, Clone, Copy)]
struct PartMesh(u32);

#[allow(dead_code)]
#[derive(Component, Clone, Copy)]
struct PartMaterial(u32);

/// Position, rotation and scale of a part, kept as plain arrays.
#[allow(dead_code)]
#[derive(Component, Clone, Copy)]
struct Placement {
    translation: [f32; 3],
    rotation: [f32; 4],
    scale: [f32; 3],
}

/// Bundle of one part, applied to the World after its parent exists.
type PartBundle = (PartOf, PartSlot, PartMesh, PartMaterial, Placement);

fn placement(i: usize) -> Placement {
    let f = i as f32;
    Placement {
        translation: [f, f * 0.5, -f],
        rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [1.0, 1.0, 1.0],
    }
}

fn part_bundle(parent: Entity, parent_index: usize, slot: usize) -> PartBundle {
    (
        PartOf(parent),
        PartSlot(slot as u8),
        PartMesh(parent_index as u32),
        PartMaterial(slot as u32),
        placement(parent_index * PARTS_PER_PARENT + slot),
    )
}

/// Spawns each parent with `World::spawn`, then each of its parts with `World::spawn`.
fn spawn_per_part(world: &mut World) {
    for i in 0..PARENTS {
        let parent = world.spawn((TileElement(i as u32), placement(i))).id();
        for slot in 0..PARTS_PER_PARENT {
            world.spawn(part_bundle(parent, i, slot));
        }
    }
}

/// Spawns all parents with `World::spawn_batch`, then all parts with one `World::spawn_batch`.
fn spawn_batch(world: &mut World) {
    let parents: Vec<Entity> = world
        .spawn_batch((0..PARENTS).map(|i| (TileElement(i as u32), placement(i))))
        .collect();
    let parts = parents.iter().enumerate().flat_map(|(i, &parent)| {
        (0..PARTS_PER_PARENT).map(move |slot| part_bundle(parent, i, slot))
    });
    world.spawn_batch(parts).for_each(|e| {
        black_box(e);
    });
}

fn spawn_batch_bench(c: &mut Criterion) {
    let mut group = c.benchmark_group("tile_spawn_apply");
    group.throughput(Throughput::Elements(PARENTS as u64));
    group.bench_function("spawn_per_part", |b| {
        b.iter_batched(
            World::new,
            |mut world| {
                spawn_per_part(&mut world);
                black_box(world)
            },
            BatchSize::LargeInput,
        );
    });
    group.bench_function("spawn_batch", |b| {
        b.iter_batched(
            World::new,
            |mut world| {
                spawn_batch(&mut world);
                black_box(world)
            },
            BatchSize::LargeInput,
        );
    });
    group.finish();
}

criterion_group!(benches, spawn_batch_bench);
criterion_main!(benches);
