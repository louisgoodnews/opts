//! No-panic smoke tests for the `.x` and `.o3d` readers (OPTS-005, OPTS-006).
//!
//! These mirror the libFuzzer targets in `fuzz/fuzz_targets/` without needing cargo-fuzz. For
//! each entry point: every prefix of a small synthetic valid input, then 2000 random byte strings
//! from a fixed seed. Samples are built in code; no game file is read. The tests assert only
//! that nothing panics.

use opts_omsi_binary::formats::o3d::parse as parse_o3d;
use opts_omsi_binary::formats::x::parse_x;

/// Random inputs per entry point.
const RANDOM_CASES: usize = 2000;
/// Longest random input in bytes.
const MAX_RANDOM_LEN: u64 = 512;
/// Fixed seed so a failure reproduces.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

const X: &str = "xof 0303txt 0032\n\
Frame Root {\n  Mesh Quad {\n    4;\n    0.0; 0.0; 0.0;,\n    2.0; 0.0; 0.0;,\n\
    2.0; 2.0; 0.0;,\n    0.0; 2.0; 0.0;;\n    1;\n    4; 0, 1, 2, 3;;\n  }\n}\n";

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

/// Synthetic `.o3d` v1 file: one triangle, a material, and an identity matrix. Same layout as
/// the self-authored sample in `o3d/parse/tests/unit.rs`.
fn o3d_sample() -> Vec<u8> {
    let mut b = vec![0x84, 0x19, 0x01];
    b.push(0x17);
    b.extend_from_slice(&3u16.to_le_bytes());
    for i in 0..3 {
        for f in [i as f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0] {
            b.extend_from_slice(&f.to_le_bytes());
        }
    }
    b.push(0x49);
    b.extend_from_slice(&1u16.to_le_bytes());
    for v in [0u16, 2, 1, 0] {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.push(0x26);
    b.extend_from_slice(&1u16.to_le_bytes());
    for f in [0.8f32, 0.8, 0.8, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 96.0] {
        b.extend_from_slice(&f.to_le_bytes());
    }
    b.push(8);
    b.extend_from_slice(b"test.bmp");
    b.push(0x79);
    for f in [
        1.0f32, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ] {
        b.extend_from_slice(&f.to_le_bytes());
    }
    b
}

/// Calls `parse` on every prefix of `sample`, then on `RANDOM_CASES` seeded random inputs.
/// Returns the number of inputs run. A panic fails the test; an error or a value is accepted.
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
fn x_reader_smoke_has_no_panic() {
    assert!(parse_x(X.as_bytes()).is_ok(), "full sample must parse");
    let runs = smoke(X.as_bytes(), |b| parse_x(b).is_ok());
    eprintln!("x_parse smoke: {runs} inputs");
    assert_eq!(runs, X.len() + 1 + RANDOM_CASES);
}

#[test]
fn o3d_reader_smoke_has_no_panic() {
    let sample = o3d_sample();
    assert!(parse_o3d(&sample).is_ok(), "full sample must parse");
    let runs = smoke(&sample, |b| parse_o3d(b).is_ok());
    eprintln!("o3d_parse smoke: {runs} inputs");
    assert_eq!(runs, sample.len() + 1 + RANDOM_CASES);
}
