//! Unit tests `honk_tests` of the parent module.

use super::*;

#[test]
fn a_stuck_driver_honks_after_their_patience_and_again_later() {
    let mut after = HONK_AFTER_S;
    let mut honks = Vec::new();
    for t in 1..=40 {
        let (fire, next) = honk(t as f32, after, 0.0);
        after = next;
        if fire {
            honks.push(t);
        }
    }
    assert_eq!(honks, [8, 20, 32]);
}

#[test]
fn a_rowdy_driver_honks_sooner_and_moving_re_arms_the_timer() {
    let (fire, after) = honk(3.0, honk(0.0, 0.0, 1.0).1, 1.0);
    assert!(fire && after > 3.0);
    assert_eq!(honk(0.0, 99.0, 0.0), (false, HONK_AFTER_S));
}
