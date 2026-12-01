//! The resume rule after a lane change: a changer below 90 % of its desired speed may accelerate
//! up to [`RESUME_MAX_ACCEL`] while the resume window of [`RESUME_S`] is open.

use super::*;
use crate::lanechange::{RESUME_MAX_ACCEL, RESUME_S};

/// The car's own acceleration limit (the IDM default).
const OWN_MAX_ACCEL: f64 = 1.4;

/// A lone changer in lane 0 at `speed`, desired 13 m/s, with the resume window open.
fn lone_changer(speed: f64, window_open: bool) -> (TrafficWorld, AgentId) {
    let mut w = two_lanes();
    let id = w
        .spawn(
            LaneId(0),
            100.0,
            speed,
            IdmParams {
                desired_speed: 13.0,
                ..IdmParams::default()
            },
        )
        .unwrap();
    if window_open {
        w.agents
            .iter_mut()
            .find(|a| a.id == id)
            .unwrap()
            .resume_until = RESUME_S;
    }
    (w, id)
}

#[test]
fn a_slow_changer_in_the_resume_window_accelerates_at_the_resume_limit() {
    let (mut w, id) = lone_changer(3.0, true);
    w.step(0.1);
    let a = w.agent(id).unwrap().accel;
    assert!(
        a > OWN_MAX_ACCEL + 0.1 && a <= RESUME_MAX_ACCEL,
        "a slow changer in the resume window accelerated at {a} m/s2, not at the resume limit"
    );
}

#[test]
fn the_resume_limit_does_not_apply_after_the_window_or_near_the_desired_speed() {
    let (mut w, id) = lone_changer(3.0, false);
    w.step(0.1);
    let a = w.agent(id).unwrap().accel;
    assert!(a <= OWN_MAX_ACCEL, "no window, yet {a} m/s2");

    // 11.9 m/s is above 90 % of 13 m/s: the car's own limit applies even in the window.
    let (mut w, id) = lone_changer(11.9, true);
    w.step(0.1);
    let a = w.agent(id).unwrap().accel;
    let own = OWN_MAX_ACCEL * (1.0 - (11.9f64 / 13.0).powi(4));
    assert!(
        (a - own).abs() < 0.02,
        "near the desired speed the car's own law applies: {a} m/s2, expected {own}"
    );
}
