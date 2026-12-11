//! Criterion benchmark of `compose_tile_ground` (M-0183, audit §7.2 item 2).
//!
//! Four layers (a base and three masked layers, as in a tile with road markings and paths) on
//! synthetic 256 × 256 textures and masks, composed at 256 and 512 pixels per tile side. The
//! synthetic pixels are written here, so no OMSI texture is needed.
//!
//! The bench ids carry the parameters: the output side in pixels and the layer count. The
//! throughput is the number of output pixels. Run with
//! `cargo bench -p opts-benchmark --bench ground_compose`.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use opts_bevy_ground::{compose_tile_ground, CpuImage, GroundLayer};

/// Side of the synthetic textures and masks, pixels.
const SOURCE_SIDE: usize = 256;
/// Output sides benched, pixels per tile edge.
const OUTPUT_SIDES: [usize; 2] = [256, 512];
/// Number of ground layers (base plus three masked layers).
const LAYERS: usize = 4;
/// Repeats per tile edge of each layer (60 = one repeat per 5 m cell).
const REPEATS: f32 = 60.0;

/// A `side` × `side` RGBA image whose bytes depend on `seed`, so the layers differ.
fn texture(side: usize, seed: usize) -> CpuImage {
    let rgba = (0..side * side * 4)
        .map(|i| ((i * 31 + seed * 97) % 251) as u8)
        .collect();
    CpuImage {
        width: side,
        height: side,
        rgba,
    }
}

/// A `side` × `side` mask whose alpha ramps across the tile, giving a partial blend weight.
fn mask(side: usize, seed: usize) -> CpuImage {
    let mut rgba = vec![0u8; side * side * 4];
    for y in 0..side {
        for x in 0..side {
            let o = (y * side + x) * 4;
            rgba[o..o + 4].fill(0);
            rgba[o + 3] = ((x * (seed + 1) + y) % 256) as u8;
        }
    }
    CpuImage {
        width: side,
        height: side,
        rgba,
    }
}

/// The four layers: a base texture and three masked layers with their own textures.
fn layers<'a>(textures: &'a [CpuImage], masks: &'a [CpuImage]) -> Vec<GroundLayer<'a>> {
    let mut out = vec![GroundLayer {
        texture: &textures[0],
        repeats: REPEATS,
        mask: None,
    }];
    for i in 1..LAYERS {
        out.push(GroundLayer {
            texture: &textures[i],
            repeats: REPEATS,
            mask: Some(&masks[i - 1]),
        });
    }
    out
}

fn ground_compose(c: &mut Criterion) {
    let textures: Vec<CpuImage> = (0..LAYERS).map(|i| texture(SOURCE_SIDE, i)).collect();
    let masks: Vec<CpuImage> = (1..LAYERS).map(|i| mask(SOURCE_SIDE, i)).collect();
    let set = layers(&textures, &masks);
    let mut group = c.benchmark_group("ground_compose");
    for &side in &OUTPUT_SIDES {
        // Checked once per run: the output must be the requested RGBA size.
        let out = compose_tile_ground(&set, side);
        assert_eq!(out.data.as_ref().map_or(0, Vec::len), side * side * 4);
        let id = BenchmarkId::from_parameter(format!("{side}px_{LAYERS}_layers"));
        group.throughput(Throughput::Elements((side * side) as u64));
        group.bench_with_input(id, &side, |b, &side| {
            b.iter(|| compose_tile_ground(black_box(&set), black_box(side)));
        });
    }
    group.finish();
}

criterion_group!(benches, ground_compose);
criterion_main!(benches);
