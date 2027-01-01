//! Unit tests of `opts-game/src/hud/fade.rs`.

use super::*;

#[test]
fn the_camera_label_is_visible_for_one_and_a_half_seconds() {
    let mut f = HudFade::hidden(CAMERA_LABEL_SECONDS - CAMERA_LABEL_FADE, CAMERA_LABEL_FADE);
    assert_eq!(f.alpha(false), 0.0);
    f.show();
    f.elapsed = 1.0;
    assert_eq!(f.alpha(false), 1.0);
    f.elapsed = 1.35;
    assert!(f.alpha(false) > 0.0 && f.alpha(false) < 1.0);
    f.elapsed = CAMERA_LABEL_SECONDS + 0.01;
    assert_eq!(f.alpha(false), 0.0);
}

#[test]
fn reduced_motion_holds_for_the_same_total_without_fading() {
    let mut f = HudFade::shown(1.2, 0.3);
    f.elapsed = 1.4;
    assert_eq!(f.alpha(true), 1.0);
    f.elapsed = 1.6;
    assert_eq!(f.alpha(true), 0.0);
}

#[test]
fn a_pinned_pill_does_not_fade() {
    let mut f = HudFade::shown(1.0, 1.0);
    f.elapsed = 99.0;
    f.pinned = true;
    assert_eq!(f.alpha(false), 1.0);
}
