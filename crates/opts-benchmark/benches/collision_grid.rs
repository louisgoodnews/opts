//! Criterion benchmark of the collision grid: `opts_collision::ColliderGrid` (a `HashMap` with
//! the default SipHash) against a bench-local CSR grid, and against a bench-local copy of the
//! HashMap grid with a cheap hasher (OPTS-239, OPTS-173).
//!
//! Setup: 10 000 synthetic boxes from a fixed seed (centres in a 1 km square, half-extents 1 to 4 m,
//! uniform headings), 16 m cells. Queries: 10 000 points in a 1.1 km square (some hit, some fall in
//! empty cells or outside the domain), at radius 0.5 m (ground probe) and 3 m (contact). Every
//! query is normalised the same way for every grid: collected into one reused buffer, sorted,
//! deduplicated. Before timing, the three grids must return identical sets for every query.
//!
//! The build bench times `CsrGrid::build` and the `ColliderGrid::insert` loop for 1 000 and
//! 10 000 boxes (one tile load). Run with
//! `cargo bench -p opts-benchmark --no-default-features --bench collision_grid`.

use std::hint::black_box;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use glam::Vec2;
use opts_collision::{ColliderGrid, Obb};

#[path = "collision_grid/csr.rs"]
mod csr;
#[path = "collision_grid/fx_grid.rs"]
mod fx_grid;

#[path = "collision_grid/scene.rs"]
mod scene;

use csr::CsrGrid;
use fx_grid::FxGrid;
use scene::{boxes, points};

/// Boxes in the scene.
const BOX_COUNT: usize = 10_000;
/// Box counts for the build bench (one tile, the full scene).
const BUILD_COUNTS: [usize; 2] = [1_000, 10_000];
/// Query points per run.
const QUERY_COUNT: usize = 10_000;
/// Query radii, metres: ground probe, contact.
const RADII: [f32; 2] = [0.5, 3.0];
/// Cell size, metres (the current world index uses 16 m).
const CELL_M: f32 = 16.0;
/// Anything that answers a radius query into a buffer of boxes (a `ColliderGrid`, or a variant).
pub trait QueryGrid {
    /// Appends the boxes the grid returns for `centre` and `radius` (duplicates allowed).
    fn query_into(&self, centre: Vec2, radius: f32, out: &mut Vec<Obb>);
}

impl QueryGrid for ColliderGrid<u32> {
    fn query_into(&self, centre: Vec2, radius: f32, out: &mut Vec<Obb>) {
        out.extend(self.query(centre, radius).copied());
    }
}

/// Sorts by centre and heading, then removes duplicates: the same normalisation for every grid.
fn normalise(out: &mut Vec<Obb>) {
    out.sort_by(|a, b| {
        a.centre
            .x
            .total_cmp(&b.centre.x)
            .then(a.centre.y.total_cmp(&b.centre.y))
            .then(a.heading.total_cmp(&b.heading))
    });
    out.dedup();
}

/// Runs every query and returns the normalised result per query (for the equality check).
fn results<G: QueryGrid>(grid: &G, points: &[Vec2], radius: f32) -> Vec<Vec<Obb>> {
    let mut out = Vec::new();
    points
        .iter()
        .map(|&p| {
            out.clear();
            grid.query_into(p, radius, &mut out);
            normalise(&mut out);
            out.clone()
        })
        .collect()
}

/// Runs every query into one reused buffer; returns the total result count (kept live).
fn run<G: QueryGrid>(grid: &G, points: &[Vec2], radius: f32, out: &mut Vec<Obb>) -> usize {
    let mut total = 0;
    for &p in points {
        out.clear();
        grid.query_into(p, radius, out);
        normalise(out);
        total += out.len();
    }
    total
}

fn collider(boxes: &[Obb]) -> ColliderGrid<u32> {
    let mut grid = ColliderGrid::new(CELL_M);
    for (i, obb) in boxes.iter().enumerate() {
        grid.insert(i as u32, *obb);
    }
    grid
}

fn fx(boxes: &[Obb]) -> FxGrid {
    let mut grid = FxGrid::new(CELL_M);
    for obb in boxes {
        grid.insert(*obb);
    }
    grid
}

/// Asserts that a variant returns the same normalised set as the reference, for every query.
fn assert_same(name: &str, reference: &[Vec<Obb>], other: &[Vec<Obb>], radius: f32) {
    assert_eq!(reference.len(), other.len());
    for (i, (a, b)) in reference.iter().zip(other).enumerate() {
        assert_eq!(a, b, "{name}: query {i} at radius {radius} differs");
    }
}

fn bench_queries(c: &mut Criterion) {
    let scene = boxes(BOX_COUNT);
    let queries = points(QUERY_COUNT);
    let hashed = collider(&scene);
    let hasher = fx(&scene);
    let csr = CsrGrid::build(&scene, CELL_M);
    for radius in RADII {
        let reference = results(&hashed, &queries, radius);
        let hits = reference.iter().filter(|r| !r.is_empty()).count();
        assert_same(
            "fx hasher",
            &reference,
            &results(&hasher, &queries, radius),
            radius,
        );
        assert_same("csr", &reference, &results(&csr, &queries, radius), radius);
        let mut group = c.benchmark_group(format!("collision_grid_query_r{radius}"));
        group.throughput(Throughput::Elements(queries.len() as u64));
        eprintln!("radius {radius} m: {hits} of {QUERY_COUNT} queries hit a box");
        let mut out = Vec::new();
        group.bench_function("hashmap_siphash", |b| {
            b.iter(|| black_box(run(&hashed, &queries, radius, &mut out)));
        });
        group.bench_function("hashmap_fx", |b| {
            b.iter(|| black_box(run(&hasher, &queries, radius, &mut out)));
        });
        group.bench_function("csr", |b| {
            b.iter(|| black_box(run(&csr, &queries, radius, &mut out)));
        });
        group.finish();
    }
}

fn bench_build(c: &mut Criterion) {
    let scene = boxes(BOX_COUNT);
    let mut group = c.benchmark_group("collision_grid_build");
    for &count in &BUILD_COUNTS {
        let subset = &scene[..count];
        group.bench_with_input(BenchmarkId::new("csr_build", count), subset, |b, s| {
            b.iter(|| black_box(CsrGrid::build(black_box(s), CELL_M)));
        });
        group.bench_with_input(
            BenchmarkId::new("collider_insert_loop", count),
            subset,
            |b, s| {
                b.iter(|| black_box(collider(black_box(s))));
            },
        );
    }
    group.finish();
}

criterion_group!(benches, bench_queries, bench_build);
criterion_main!(benches);
