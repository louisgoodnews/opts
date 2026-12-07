//! Field-by-field parity of the traffic-light group copies with the parser's values (S9e).

use super::signal::*;
use opts_omsi::formats::scenery::{ScoPhase, ScoTrafficLightGroup, ScoTrafficLightProgram};

/// A group with two programs and every field set to a value that differs from the defaults.
fn full_group() -> ScoTrafficLightGroup {
    ScoTrafficLightGroup {
        cycle_time_sec: 99.99,
        programs: vec![
            ScoTrafficLightProgram {
                name: "Main".to_string(),
                phases: vec![
                    ScoPhase {
                        state: 6,
                        duration_sec: 12.5,
                    },
                    ScoPhase {
                        state: 9,
                        duration_sec: 3.0,
                    },
                ],
                approach_distance_m: Some(50.0),
            },
            ScoTrafficLightProgram {
                name: "Side".to_string(),
                phases: vec![ScoPhase {
                    state: 0,
                    duration_sec: 20.0,
                }],
                approach_distance_m: None,
            },
        ],
    }
}

#[test]
fn a_group_copies_every_field_of_the_parser() {
    let g = full_group();
    let r = signal_group_from_sco(&g);
    assert_eq!(r.cycle_time_sec, 99.99);
    assert_eq!(r.period_sec, g.period_sec());
    assert_eq!(r.programs.len(), 2);
    assert_eq!(r.programs[0].name, "Main");
    assert_eq!(r.programs[0].phases[0].state, 6);
    assert_eq!(r.programs[0].phases[0].duration_sec, 12.5);
    assert_eq!(r.programs[0].phases[1].state, 9);
    assert_eq!(r.programs[0].phases[1].duration_sec, 3.0);
    assert_eq!(r.programs[0].approach_distance_m, Some(50.0));
    assert_eq!(r.programs[1].name, "Side");
    assert_eq!(r.programs[1].phases[0].state, 0);
    assert_eq!(r.programs[1].phases[0].duration_sec, 20.0);
    assert_eq!(r.programs[1].approach_distance_m, None);
}

#[test]
fn a_group_rebuilds_the_parser_value_exactly() {
    let g = full_group();
    assert_eq!(parsed_signal_group(&signal_group_from_sco(&g)), g);
}

#[test]
fn the_period_is_the_parsers_own_value() {
    let g = full_group();
    // The longest program (15.5 s) is shorter than the stated cycle time (99.99 s).
    assert_eq!(signal_group_from_sco(&g).period_sec, 99.99);
}
