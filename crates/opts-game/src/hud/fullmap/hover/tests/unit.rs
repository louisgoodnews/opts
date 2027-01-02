//! Tests of the hover: the hit test on the full-size map and the label text built from a record.

use super::*;
use bevy::math::{DVec2, Vec2};
use opts_core::formats::timetable::ScheduledStop;
use opts_traffic::AgentId;
use opts_world_load::traffic::{RunRef, ScheduledBus};

use super::pick::PICK_RADIUS_PX;
use super::text::clock_text;
use crate::hud::fullmap::viewport::Viewport;

const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);

fn view() -> Viewport {
    // 500 m across the 720 px: 1.44 px per metre, the centre of the map at the screen centre.
    Viewport::new(DVec2::ZERO, 500.0)
}

fn bus_at(id: u64, x: f64, y: f64, course: Vec<ScheduledStop>, next_stop: usize) -> ScheduledBus {
    ScheduledBus {
        id: AgentId(id),
        run: RunRef {
            line_file: "5".into(),
            tour: 0,
            run: 0,
        },
        position: [x, y],
        heading: 0.0,
        line: "5".into(),
        destination: "Zentrum".into(),
        course,
        next_stop,
    }
}

fn stop(station_id: u32, name: &str, arrival_s: f32) -> ScheduledStop {
    ScheduledStop {
        station_id,
        name: name.into(),
        arrival_s,
        departure_s: arrival_s + 10.0,
        distance_m: None,
    }
}

/// The screen position of the world origin: the middle of the screen.
fn centre() -> Vec2 {
    SCREEN / 2.0
}

#[test]
fn the_cursor_on_a_bus_picks_that_bus() {
    let buses = vec![bus_at(1, 0.0, 0.0, Vec::new(), 0)];
    let at = centre() + Vec2::new(3.0, -2.0);
    assert_eq!(nearest_bus(&buses, &view(), SCREEN, at), Some(0));
}

#[test]
fn the_cursor_away_from_every_bus_picks_none() {
    let buses = vec![bus_at(1, 0.0, 0.0, Vec::new(), 0)];
    let far = centre() + Vec2::new(PICK_RADIUS_PX * 3.0, 0.0);
    assert_eq!(nearest_bus(&buses, &view(), SCREEN, far), None);
    assert_eq!(nearest_bus(&[], &view(), SCREEN, centre()), None);
}

#[test]
fn the_nearest_of_two_buses_in_reach_is_picked() {
    // Bus 1 is 2 px east of the cursor, bus 2 on it: bus 2 is the nearer one.
    let buses = vec![
        bus_at(1, 2.0 / 1.44, 0.0, Vec::new(), 0),
        bus_at(2, 0.0, 0.0, Vec::new(), 0),
    ];
    assert_eq!(nearest_bus(&buses, &view(), SCREEN, centre()), Some(1));
}

#[test]
fn the_label_lists_line_destination_and_course_with_the_next_stop_marked() {
    let course = vec![
        stop(10, "Hauptbahnhof", 3600.0),
        stop(11, "Markt", 3720.0),
        stop(12, "Ende", 3900.0),
    ];
    let bus = bus_at(1, 0.0, 0.0, course, 1);
    let text = bus_label(&bus, &words());
    assert_eq!(
        text,
        "Line: 5\nDestination: Zentrum\nCourse:\n  01:00 Hauptbahnhof\n> 01:02 Markt\n  01:05 Ende"
    );
}

#[test]
fn a_bus_past_its_last_stop_marks_none_and_a_bus_without_course_has_three_rows() {
    let course = vec![stop(10, "A", 60.0)];
    let past = bus_label(&bus_at(1, 0.0, 0.0, course, 1), &words());
    assert!(!past.contains('>'), "{past}");
    let empty = bus_label(&bus_at(1, 0.0, 0.0, Vec::new(), 0), &words());
    assert_eq!(empty.lines().count(), 3);
}

#[test]
fn a_stop_without_a_name_shows_its_station_id_and_a_run_past_midnight_wraps() {
    let course = vec![stop(4711, "", 90_000.0)];
    let text = bus_label(&bus_at(1, 0.0, 0.0, course, 0), &words());
    assert!(text.ends_with("> 01:00 #4711"), "{text}");
}

#[test]
fn the_clock_text_is_hours_and_minutes_after_midnight() {
    assert_eq!(clock_text(0.0), "00:00");
    assert_eq!(clock_text(3661.0), "01:01");
    assert_eq!(clock_text(86_399.0), "23:59");
    assert_eq!(clock_text(-5.0), "00:00");
}

fn words() -> BusWords<'static> {
    BusWords {
        line: "Line",
        destination: "Destination",
        course: "Course",
    }
}
