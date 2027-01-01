//! Unit tests of `opts-catalogue/src/native_packs.rs`.

use super::NativePackError;

/// Clippy refuses error types of 128 bytes and more. A path takes 8 bytes more on Windows than
/// on Linux, so the limit here is low enough to notice the growth on every system.
#[test]
fn the_error_stays_small_enough_for_windows() {
    let size = size_of::<NativePackError>();
    assert!(size <= 96, "NativePackError has {size} bytes");
}
