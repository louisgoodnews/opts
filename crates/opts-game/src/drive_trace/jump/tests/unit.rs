//! Unit tests of `opts-game/src/drive_trace/jump.rs`.

use super::JumpWatch;

#[test]
fn the_first_frame_is_never_a_jump() {
    let mut w = JumpWatch::new(2.0);
    assert_eq!(w.observe(1.0e6, -2.0e6), None);
}

#[test]
fn a_normal_step_is_not_reported() {
    let mut w = JumpWatch::new(2.0);
    w.observe(0.0, 0.0);
    assert_eq!(w.observe(0.4, 0.0), None);
}

#[test]
fn a_seventy_metre_step_is_reported_with_its_length() {
    let mut w = JumpWatch::new(2.0);
    w.observe(0.0, 0.0);
    let step = w.observe(70.0, 0.0).expect("a jump");
    assert!((step - 70.0).abs() < 1e-9, "{step}");
}

#[test]
fn reset_forgets_the_last_position() {
    let mut w = JumpWatch::new(2.0);
    w.observe(0.0, 0.0);
    w.reset();
    assert_eq!(w.observe(500.0, 0.0), None);
}
