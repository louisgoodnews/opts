//! libFuzzer target for the text `.hof` depot and route reader (OPTS-005, OPTS-006).
//!
//! Run with `cargo fuzz run hof_parse` from the `fuzz/` directory (needs cargo-fuzz).

#![no_main]

use libfuzzer_sys::fuzz_target;
use opts_omsi_vehicles::formats::vehicles::HofFile;

fuzz_target!(|data: &[u8]| {
    let _ = HofFile::parse_bytes(data);
});
