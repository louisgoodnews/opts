//! libFuzzer target for the text DirectX `.x` mesh reader (OPTS-005, OPTS-006).
//!
//! Run with `cargo fuzz run x_parse` from the repository root (needs cargo-fuzz).

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = opts_omsi_binary::formats::x::parse_x(data);
});
