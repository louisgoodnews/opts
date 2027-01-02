//! Tests of the stop display callbacks: the next departure of a stop with a timetable, and the
//! default text for a stop the timetable does not name.
use super::*;
use opts_traffic_schedule::{Departure, StopBoards};

/// Stop 100 has one run, departing at 10:00 (36,000 s) on every day.
fn boards() -> Arc<StopBoards> {
    let dep = Departure {
        time_of_day_s: 36_000.0,
        terminus: "Ziel".to_string(),
        line: "11".to_string(),
        days: 0x7f,
    };
    Arc::new(StopBoards::from_departures([(100, dep)]))
}

fn handler(station: u32, time_s: f32, weekday: u32) -> ExternalHandler {
    let clock = Arc::new(Mutex::new(StopClock { time_s, weekday }));
    stop_board_callbacks(StopBoardContext {
        station,
        boards: boards(),
        clock,
    })
}

/// Calls `name` with argument `index`; returns the pushed string or number.
fn call(h: &mut ExternalHandler, name: &str, index: f32) -> (Option<String>, Option<f32>) {
    let mut st = Stacks::default();
    st.numbers.push(index);
    assert!(h(name, &mut st), "{name} is handled");
    (st.strings.pop(), st.numbers.pop())
}

#[test]
fn a_stop_with_a_timetable_gives_its_next_departure() {
    let mut h = handler(100, 36_000.0 - 120.0, 1);
    let (line, _) = call(&mut h, "getarrbusline", 0.0);
    assert_eq!(line.as_deref(), Some("11"));
    let (terminus, _) = call(&mut h, "getarrbusterminus", 0.0);
    assert_eq!(terminus.as_deref(), Some("Ziel"));
    let (_, minutes) = call(&mut h, "getarrbustimediff", 0.0);
    assert_eq!(minutes, Some(2.0));
}

#[test]
fn a_stop_the_timetable_does_not_name_shows_the_default_text() {
    let mut h = handler(999, 0.0, 1);
    assert_eq!(
        call(&mut h, "getarrbusterminus", 0.0).0.as_deref(),
        Some(DEFAULT_TEXT)
    );
    assert_eq!(call(&mut h, "getarrbustimediff", 0.0).1, Some(0.0));
}

#[test]
fn a_position_past_the_departures_shows_the_default_text() {
    let mut h = handler(100, 36_000.0 - 120.0, 1);
    assert_eq!(
        call(&mut h, "getarrbusterminus", 5.0).0.as_deref(),
        Some(DEFAULT_TEXT)
    );
}

#[test]
fn other_callbacks_are_not_handled() {
    let mut h = handler(100, 0.0, 1);
    let mut st = Stacks::default();
    assert!(!h("getttdelay", &mut st));
}
