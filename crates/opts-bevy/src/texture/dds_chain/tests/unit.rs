//! Unit tests of `opts-bevy/src/texture/dds_chain.rs`.

use super::*;

#[test]
fn identical_layouts_are_copied_unchanged() {
    let data: Vec<u8> = (0..chain_bytes(64, 64, 4, 8)).map(|i| i as u8).collect();
    assert_eq!(relayout_chain(&data, (64, 64), (64, 64), 4, 8), Some(data));
}

#[test]
fn rounded_extent_changes_the_layout_from_level_3() {
    // 519 -> 520: level 3 has 16 blocks per axis in the file but 17 for the GPU.
    assert_eq!(level_blocks(519, 300, 3), (16, 10));
    assert_eq!(level_blocks(520, 300, 3), (17, 10));
    assert_eq!(level_blocks(519, 300, 2), (33, 19));
    assert_eq!(level_blocks(520, 300, 2), (33, 19));
    // 1025 -> 1028 (the old test case): levels differ although the base blocks agree.
    assert_ne!(
        chain_bytes(256, 1025, 11, 16),
        chain_bytes(256, 1028, 11, 16)
    );
}

#[test]
fn blocks_are_kept_in_place_and_edges_repeated() {
    // File 6x6 (2x2 blocks) rounded to 8x8 (2x2 blocks): same layout.
    // File 9 wide (3 blocks) vs rounded 12 (3 blocks) at level 0, level 1: 4 -> 1 block vs 6 -> 2.
    let (file, gpu, levels, bb) = ((9, 4), (12, 4), 2, 8);
    let mut data = Vec::new();
    for tag in 0..3u8 {
        data.extend([tag; 8]); // level 0: three blocks 0,1,2
    }
    data.extend([9u8; 8]); // level 1: one block
    let out = relayout_chain(&data, file, gpu, levels, bb).expect("relaid");
    assert_eq!(out.len(), chain_bytes(12, 4, 2, 8));
    assert_eq!(&out[0..8], &[0u8; 8]);
    assert_eq!(&out[16..24], &[2u8; 8]);
    // Level 1 of 12x4 is 6x2 -> 2x1 blocks; both repeat the single file block.
    assert_eq!(&out[24..32], &[9u8; 8]);
    assert_eq!(&out[32..40], &[9u8; 8]);
}

#[test]
fn short_data_is_rejected() {
    assert_eq!(relayout_chain(&[0; 10], (64, 64), (64, 64), 3, 8), None);
}
