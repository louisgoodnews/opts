//! libFuzzer target for the binary `.map.terrain` height grid reader (OPTS-006).
//!
//! Run with `cargo fuzz run map_terrain_parse` from the repository root (needs cargo-fuzz).

#![no_main]

use libfuzzer_sys::fuzz_target;
use opts_omsi_map::formats::map::terrain::MapTerrain;

fuzz_target!(|data: &[u8]| {
    let _ = MapTerrain::parse(data);
});
