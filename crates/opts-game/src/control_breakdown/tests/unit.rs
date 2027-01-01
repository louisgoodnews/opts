//! Unit tests of `opts-game/src/control_breakdown.rs`.

use super::*;

fn failed() -> ElectricsFault {
    let mut fault = ElectricsFault::new(1);
    fault.advance(f32::MAX);
    fault
}

#[test]
fn a_standing_fault_shows_in_the_state() {
    let fault = failed();
    let answer = describe(BreakdownMode::On, &fault);
    assert_eq!(answer["failed"], json!(true));
    assert_eq!(answer["flag"], json!(1.0));
    assert_eq!(answer["mode"], json!("on"));
}

#[test]
fn a_stopped_repair_clears_the_fault() {
    let mut fault = failed();
    let answer = apply(
        BreakdownMode::On,
        &mut fault,
        false,
        &json!({"repair": true}),
    );
    assert_eq!(answer["failed"], json!(false), "repair clears the failure");
    assert_eq!(answer["flag"], json!(0.0));
    assert_eq!(answer["refused"], json!(false));
}

#[test]
fn a_repair_while_moving_is_refused_and_the_fault_stands() {
    let mut fault = failed();
    let answer = apply(
        BreakdownMode::On,
        &mut fault,
        true,
        &json!({"repair": true}),
    );
    assert_eq!(answer["refused"], json!(true));
    assert!(fault.is_failed());
}

#[test]
fn a_plain_read_changes_nothing() {
    let mut fault = failed();
    let answer = apply(BreakdownMode::On, &mut fault, false, &json!({}));
    assert!(answer.get("refused").is_none());
    assert!(fault.is_failed());
}
