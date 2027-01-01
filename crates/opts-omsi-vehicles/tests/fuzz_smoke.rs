//! No-panic smoke test for the `.bus` vehicle manifest reader (OPTS-006).
//!
//! Mirrors `fuzz/fuzz_targets/bus_parse.rs` without needing cargo-fuzz: every prefix of a small
//! synthetic manifest, then 2000 random byte strings from a fixed seed. The sample is built in
//! code; no game file is read. The test asserts only that nothing panics.

use opts_omsi_vehicles::formats::vehicles::BusManifest;

/// Random inputs.
const RANDOM_CASES: usize = 2000;
/// Longest random input in bytes.
const MAX_RANDOM_LEN: u64 = 512;
/// Fixed seed so a failure reproduces.
const SEED: u64 = 0x9E37_79B9_7F4A_7C15;

const BUS: &str = "[friendlyname]\nMAN\nNL202\nBVG Standard\n\n[description]\nStandard\n[end]\n\
[coupling_front]\n0\n4.5\n0.3\n\n[coupling_front_character]\n52.5\n-20\n20\n1\n";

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

#[test]
fn bus_reader_smoke_has_no_panic() {
    let sample = BUS.as_bytes();
    assert!(
        BusManifest::parse_bytes(sample).is_ok(),
        "full sample must parse"
    );
    let mut runs = 0;
    for end in 0..=sample.len() {
        let _ = BusManifest::parse_bytes(&sample[..end]);
        runs += 1;
    }
    let mut rng = XorShift(SEED);
    for _ in 0..RANDOM_CASES {
        let len = (rng.next_u64() % (MAX_RANDOM_LEN + 1)) as usize;
        let input: Vec<u8> = (0..len).map(|_| rng.next_u64() as u8).collect();
        let _ = BusManifest::parse_bytes(&input);
        runs += 1;
    }
    eprintln!("bus_parse smoke: {runs} inputs");
    assert_eq!(runs, sample.len() + 1 + RANDOM_CASES);
}
