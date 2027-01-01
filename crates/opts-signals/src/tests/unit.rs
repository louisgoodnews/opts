//! Unit tests of `opts-signals/src/lib.rs`.

use super::*;

#[test]
fn programs_of_a_group_share_the_period() {
    // Car green 10..20 s, pedestrian green 30..40 s, both in a 60 s group; the pedestrian
    // program sums to only 40 s and holds its final red.
    let car = SignalProgram::in_period(vec![(0, 10.0), (6, 10.0), (0, 40.0)], 60.0, 0.0);
    let ped = SignalProgram::in_period(vec![(0, 30.0), (6, 10.0), (0, 0.0)], 60.0, 0.0);
    let (car, ped) = (car.unwrap(), ped.unwrap());
    assert_eq!(ped.cycle(), 60.0);
    for k in 0..3 {
        let base = 60.0 * f64::from(k);
        for t in 0..60 {
            let t = base + f64::from(t) + 0.5;
            let both = car.aspect_at(t) == Aspect::Go && ped.aspect_at(t) == Aspect::Go;
            assert!(!both, "t={t}");
        }
        assert_eq!(ped.state_at(base + 45.0), 0, "final state held");
        assert_eq!(ped.state_at(base + 35.0), 6);
    }
}

#[test]
fn state_ranges_follow_the_signal_head_script() {
    let a = Aspect::from_state;
    assert_eq!([a(0), a(2), a(3), a(5)], [Aspect::Stop; 4]);
    assert_eq!([a(6), a(8)], [Aspect::Go; 2]);
    assert_eq!([a(9), a(11)], [Aspect::Yellow; 2]);
    assert_eq!([a(12), a(40)], [Aspect::Off; 2]);
}

#[test]
fn the_program_repeats_and_wraps() {
    // The Gladbeck program: green 2+30, yellow 5, red 33, red-yellow 2, green 6+4 = 82 s.
    let p = SignalProgram::new(
        vec![
            (6, 2.0),
            (6, 30.0),
            (9, 5.0),
            (0, 33.0),
            (3, 2.0),
            (6, 6.0),
            (6, 4.0),
        ],
        0.0,
    )
    .unwrap();
    assert_eq!(p.cycle(), 82.0);
    assert_eq!(p.aspect_at(0.0), Aspect::Go);
    assert_eq!(p.aspect_at(31.9), Aspect::Go);
    assert_eq!(p.aspect_at(32.5), Aspect::Yellow);
    assert_eq!(p.aspect_at(40.0), Aspect::Stop);
    assert_eq!(p.aspect_at(71.0), Aspect::Stop); // red + yellow
    assert_eq!(p.aspect_at(73.0), Aspect::Go);
    // Green runs through the end of the cycle into the start of the next.
    assert_eq!(p.aspect_at(81.9), Aspect::Go);
    assert_eq!(p.aspect_at(82.0 * 5.0 + 1.0), Aspect::Go);
    assert_eq!(p.aspect_at(-1.0), Aspect::Go);
}

#[test]
fn empty_or_zero_length_programs_are_rejected() {
    assert!(SignalProgram::new(Vec::new(), 0.0).is_none());
    assert!(SignalProgram::new(vec![(6, 0.0)], 0.0).is_none());
}
