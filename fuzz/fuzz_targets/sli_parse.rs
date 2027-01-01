//! libFuzzer target for the text `.sli` spline profile reader (OPTS-005, OPTS-006).
//!
//! Run with `cargo fuzz run sli_parse` from the `fuzz/` directory (needs cargo-fuzz).

#![no_main]

use libfuzzer_sys::fuzz_target;
use opts_omsi_scenery::formats::scenery::sli::SplineProfile;

fuzz_target!(|data: &[u8]| {
    let _ = SplineProfile::parse(data);
});
