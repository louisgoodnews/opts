//! libFuzzer target for the text `.bus` vehicle manifest reader (OPTS-006).
//!
//! Run with `cargo fuzz run bus_parse` from the repository root (needs cargo-fuzz).

#![no_main]

use libfuzzer_sys::fuzz_target;
use opts_omsi_vehicles::formats::vehicles::BusManifest;

fuzz_target!(|data: &[u8]| {
    let _ = BusManifest::parse_bytes(data);
});
