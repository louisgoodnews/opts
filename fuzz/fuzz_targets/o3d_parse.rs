//! libFuzzer target for the binary `.o3d` mesh reader (OPTS-006).
//!
//! Run with `cargo fuzz run o3d_parse` from the repository root (needs cargo-fuzz).

#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = opts_omsi_binary::formats::o3d::parse(data);
});
