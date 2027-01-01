//! No-panic smoke tests for the `.map` tile reader and the `.map.terrain` height grid reader
//! (OPTS-006).
//!
//! Mirrors `fuzz/fuzz_targets/map_tile_parse.rs` and `map_terrain_parse.rs` without needing
//! cargo-fuzz: every prefix of a small synthetic input, then 2000 random byte strings from a
//! fixed seed. Samples are built in code; no game file is read. The tests assert only that
//! nothing panics.

use opts_omsi_map::formats::map::terrain::MapTerrain;
use opts_omsi_map::formats::map::tile::MapTile;

/// Random inputs per entry point.
const RANDOM_CASES: usize = 2000;
/// Longest random input in bytes.
const MAX_RANDOM_LEN: u64 = 512;
/// Fixed seed so a failure reproduces.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

const TILE: &str = "[version]\n14\n\n[object]\n0\nSynthetic\\prop.sco\n42\n1\n2\n0\n90\n0\n0\n1\n\n\nSynthetic prop\n";

/// xorshift64: a small deterministic generator, so no `rand` dependency is needed.
struct XorShift(u64);

impl XorShift {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
}

/// Synthetic `.map.terrain` grid: 2 cells per edge, so 3 x 3 heights after the 4-byte count.
fn terrain_sample() -> Vec<u8> {
    let mut b = 2u32.to_le_bytes().to_vec();
    for h in [0.0f32, 1.0, 2.0, 1.5, 2.5, 3.0, 0.5, 1.0, 1.25] {
        b.extend_from_slice(&h.to_le_bytes());
    }
    b
}

/// Calls `parse` on every prefix of `sample`, then on `RANDOM_CASES` seeded random inputs.
/// Returns the number of inputs run.
fn smoke(sample: &[u8], parse: impl Fn(&[u8]) -> bool) -> usize {
    let mut runs = 0;
    for end in 0..=sample.len() {
        let _ = parse(&sample[..end]);
        runs += 1;
    }
    let mut rng = XorShift(SEED);
    for _ in 0..RANDOM_CASES {
        let len = (rng.next_u64() % (MAX_RANDOM_LEN + 1)) as usize;
        let input: Vec<u8> = (0..len).map(|_| rng.next_u64() as u8).collect();
        let _ = parse(&input);
        runs += 1;
    }
    runs
}

#[test]
fn tile_reader_smoke_has_no_panic() {
    assert!(
        MapTile::parse(TILE.as_bytes()).is_ok(),
        "full sample must parse"
    );
    let runs = smoke(TILE.as_bytes(), |b| MapTile::parse(b).is_ok());
    eprintln!("map_tile_parse smoke: {runs} inputs");
    assert_eq!(runs, TILE.len() + 1 + RANDOM_CASES);
}

#[test]
fn terrain_reader_smoke_has_no_panic() {
    let sample = terrain_sample();
    assert!(MapTerrain::parse(&sample).is_ok(), "full sample must parse");
    let runs = smoke(&sample, |b| MapTerrain::parse(b).is_ok());
    eprintln!("map_terrain_parse smoke: {runs} inputs");
    assert_eq!(runs, sample.len() + 1 + RANDOM_CASES);
}
