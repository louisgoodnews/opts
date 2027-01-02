//! Unit tests `parked_tests` of the parent module.

use super::bay_occupied;

#[test]
fn the_share_of_occupied_bays_follows_the_setting_and_only_grows() {
    let hashes: Vec<u64> = (0..20_000u64)
        .map(|i| {
            let mut h = i.wrapping_add(0x9E37_79B9_7F4A_7C15);
            h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            h ^ (h >> 31)
        })
        .collect();
    let count = |p: u64| hashes.iter().filter(|h| bay_occupied(**h, p)).count();
    assert_eq!(count(0), 0);
    assert_eq!(count(1000), hashes.len());
    let half = count(500) as f64 / hashes.len() as f64;
    assert!((half - 0.5).abs() < 0.02, "{half}");
    assert!(hashes
        .iter()
        .all(|h| !bay_occupied(*h, 300) || bay_occupied(*h, 600)));
}
