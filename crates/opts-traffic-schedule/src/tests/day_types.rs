//! Day types of tours and night runs: a line file with two day-type tours selects the right one
//! per weekday, and a night-only run is active at night and absent in the day.
use opts_core::formats::timetable::{parse_busstops, parse_line, parse_trip, Timetables};

use super::*;

/// A stop pair (`Ponttor`, `Bushof`) and one trip file per name, each a two-stop run.
fn trip_file(line: &str) -> Vec<u8> {
    format!(
        "[trip]\n\nVaals\n{line}\n[station_typ2]\n100\n[station_typ2]\n101\n[profile]\nstandard\n6.0\n[profile_man_arr_time]\n0\n0.0\n[profile_man_arr_time]\n1\n6.0\n"
    )
    .into_bytes()
}

fn stops() -> Vec<u8> {
    b"[busstop]\nPonttor\n1\n100\n0\n0\n\n[busstop]\nBushof\n1\n101\n0\n0\n\n".to_vec()
}

/// Line `92` with a Monday-Friday tour (`92_WD`, 06:00) and a Saturday tour (`92_SA`, 06:00).
fn two_day_types() -> Timetables {
    let line = b"[userallowed]\n[priority]\n1\n[newtour]\nMo-Fr 6\nBus\n1\n[addtrip]\n92_WD\n0\n360.000\n[newtour]\nSa 4\nBus\n1\n[addtrip]\n92_SA\n0\n360.000\n";
    Timetables::from_parts(
        parse_busstops(&stops()),
        vec![("92".into(), parse_line(line))],
        vec![
            ("92_WD".into(), parse_trip(&trip_file("92"))),
            ("92_SA".into(), parse_trip(&trip_file("92"))),
        ],
    )
}

/// The trip names of the runs active at `now_s` on `weekday`.
fn active_trips(tt: &Timetables, now_s: f64, weekday: u32) -> Vec<String> {
    active_runs(tt, now_s, 600.0, 4.0 * 3600.0, Some(weekday))
        .into_iter()
        .map(|(_, s)| s.trip)
        .collect()
}

#[test]
fn a_tour_names_its_days_and_a_name_without_days_runs_every_day() {
    assert!(tour_runs_on("Mo-Fr 6", 3) && !tour_runs_on("Mo-Fr 6", 6));
    assert!(tour_runs_on("Sa 4", 6) && !tour_runs_on("Sa 4", 7));
    assert!(tour_runs_on("So 2", 7) && !tour_runs_on("So 2", 1));
    assert!(tour_runs_on("Sa+So 1", 7) && !tour_runs_on("Sa+So 1", 5));
    assert!(tour_runs_on("Mo-So 1", 1) && tour_runs_on("Mo-So 1", 7));
    assert!(tour_runs_on("MOFR_NORD", 2), "no day word: every day");
}

#[test]
fn each_day_type_selects_its_own_tour() {
    let tt = two_day_types();
    // Wednesday 05:55: the Monday-Friday run is on the road; the Saturday run is not.
    assert_eq!(active_trips(&tt, 5.0 * 3600.0 + 55.0 * 60.0, 3), ["92_WD"]);
    // Saturday at the same clock: the Saturday run only.
    assert_eq!(active_trips(&tt, 5.0 * 3600.0 + 55.0 * 60.0, 6), ["92_SA"]);
    // Sunday: neither tour runs.
    assert!(active_trips(&tt, 5.0 * 3600.0 + 55.0 * 60.0, 7).is_empty());
}

#[test]
fn a_night_run_is_active_at_night_and_absent_in_the_day() {
    // Line 13N: one tour every day, with runs at 00:10 and 23:30.
    let line = b"[userallowed]\n[priority]\n1\n[newtour]\nMo-So 1\nBus\n1\n[addtrip]\n13N_A\n0\n10.000\n[addtrip]\n13N_B\n0\n1410.000\n";
    let tt = Timetables::from_parts(
        parse_busstops(&stops()),
        vec![("13N".into(), parse_line(line))],
        vec![
            ("13N_A".into(), parse_trip(&trip_file("13N"))),
            ("13N_B".into(), parse_trip(&trip_file("13N"))),
        ],
    );
    let noon = 12.0 * 3600.0;
    assert!(
        active_trips(&tt, noon, 4).is_empty(),
        "no night run at noon"
    );
    let just_past_midnight = 5.0 * 60.0;
    assert_eq!(active_trips(&tt, just_past_midnight, 4), ["13N_A"]);
    let late_evening = 23.0 * 3600.0 + 25.0 * 60.0;
    assert_eq!(active_trips(&tt, late_evening, 4), ["13N_B"]);
}
