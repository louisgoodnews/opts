//! Tests of the stop departure index: a stop with a timetable gives its next departures, a stop
//! the timetable does not name gives none, and the clock wraps at midnight.
use super::*;
use opts_core::formats::timetable::{parse_busstops, parse_line, parse_trip};

const STOPS: &str = "---------------------------\r\nTime Table BusStopList File\r\n---------------------------\r\n\r\n[busstop]\r\nHeuvel\r\n79\r\n100\r\n5.0000000000\r\n0\r\n\r\n\r\n[busstop]\r\n\r\n58\r\n101\r\n2.0000000000\r\n0\r\n\r\n";
const LINE: &str = "------------------------\r\nTime Table Line File\r\n------------------------\r\n\r\n[userallowed]\r\n\r\n[priority]\r\n2\r\n------------------------------------\r\n\r\n[newtour]\r\nMOFR_NORD\r\nGelenk ASEAG\r\n799\r\n\r\n------------------------------------\r\n\r\n  Dep.: 4:54:0\r\n[addtrip]\r\n11_IGA\r\n1\r\n294.000\r\n\r\n  Dep.: 5:24:0\r\n[addtrip]\r\n11_IGA\r\n0\r\n324.000\r\n";
const TRIP: &str = "-----------------------\r\nTime Table Trip File\r\n-----------------------\r\n\r\n[trip]\r\n\r\nHoengen I G A\r\n11\r\n\r\n.........................\r\n        Stations\r\n.........................\r\n\r\n[station_typ2]\r\n100\r\n\r\n[station_typ2]\r\n101\r\n\r\n[profile]\r\nstandard\r\n8.000\r\n\r\n[profile_man_arr_time]\r\n0\r\n0.000\r\n[profile_man_arr_time]\r\n1\r\n2.000\r\n";

fn timetables() -> Timetables {
    Timetables::from_parts(
        parse_busstops(STOPS.as_bytes()),
        vec![("11".into(), parse_line(LINE.as_bytes()))],
        vec![("11_IGA".into(), parse_trip(TRIP.as_bytes()))],
    )
}

/// The scheduled departure from station 100 of the first run (the reference for the tests).
fn first_departure_at_100() -> f32 {
    let run = timetables().schedule("11", 0, 0).expect("the run exists");
    run.stops
        .iter()
        .find(|s| s.station_id == 100)
        .expect("stop 100")
        .departure_s
}

#[test]
fn a_stop_with_a_timetable_gives_its_next_departures() {
    let tt = StopBoards::build(&timetables());
    let dep = first_departure_at_100();
    assert!(tt.knows(100));
    // A minute before the first departure of the stop, on every weekday of the tour's days.
    let next = (1..=7u32)
        .map(|d| tt.next(100, dep - 60.0, d, 3))
        .find(|v| !v.is_empty())
        .expect("the run runs on some weekday");
    assert!((next[0].1 - 60.0).abs() < 1e-3, "wait {}", next[0].1);
    assert_eq!(next[0].0.line, "11");
    assert!(next.windows(2).all(|w| w[0].1 <= w[1].1), "soonest first");
}

#[test]
fn a_stop_the_timetable_does_not_name_has_no_departures() {
    let tt = StopBoards::build(&timetables());
    assert!(!tt.knows(999));
    assert!(tt.next(999, 0.0, 1, 3).is_empty());
}

#[test]
fn the_count_limits_the_departures_and_a_clock_past_midnight_wraps() {
    let tt = StopBoards::build(&timetables());
    let dep = first_departure_at_100();
    let at_day_end = (dep - 60.0) + 86_400.0;
    let one = (1..=7u32)
        .map(|d| tt.next(100, at_day_end, d, 1))
        .find(|v| !v.is_empty())
        .expect("a departure on some weekday");
    assert_eq!(one.len(), 1);
    assert!((one[0].1 - 60.0).abs() < 1e-3, "wait {}", one[0].1);
}
