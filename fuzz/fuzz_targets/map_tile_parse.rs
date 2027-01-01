//! libFuzzer target for the `.map` tile reader (OPTS-006).
//!
//! Run with `cargo fuzz run map_tile_parse` from the repository root (needs cargo-fuzz).

#![no_main]

use libfuzzer_sys::fuzz_target;
use opts_omsi_map::formats::map::tile::MapTile;

fuzz_target!(|data: &[u8]| {
    let _ = MapTile::parse(data);
});
