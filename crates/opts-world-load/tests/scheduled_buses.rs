//! The scheduled AI buses as data: each bus keeps its line, destination and course, and the next
//! stop index follows the clock.

use opts_core::formats::timetable::{ActiveSchedule, ScheduledStop};
use opts_traffic::AgentId;
use opts_world_load::traffic::{RunRef, ScheduledTraffic};

fn stop(station_id: u32, name: &str, arrival_s: f32, departure_s: f32) -> ScheduledStop {
    ScheduledStop {
        station_id,
        name: name.to_string(),
        arrival_s,
        departure_s,
        distance_m: None,
    }
}

/// Line "5" to "Zentrum": three stops, each standing ten seconds.
fn fixture() -> ActiveSchedule {
    ActiveSchedule {
        line_file: "5".into(),
        tour: "T1".into(),
        trip: "5_1".into(),
        title: "Zentrum".into(),
        line: "5".into(),
        start_s: 100.0,
        stops: vec![
            stop(11, "Bahnhof", 100.0, 110.0),
            stop(12, "Markt", 200.0, 210.0),
            stop(13, "Zentrum", 300.0, 310.0),
        ],
    }
}

fn run() -> RunRef {
    RunRef {
        line_file: "5".into(),
        tour: 0,
        run: 1,
    }
}

#[test]
fn a_scheduled_run_yields_a_record_with_its_line_destination_and_course() {
    let mut sched = ScheduledTraffic::default();
    let schedule = fixture();
    sched.record_bus(AgentId(7), run(), schedule.clone());

    let poses = [(AgentId(7), [12.5, -3.0], 0.25)];
    let buses = sched.buses(&poses, 150.0);

    assert_eq!(buses.len(), 1);
    let bus = &buses[0];
    assert_eq!(bus.id, AgentId(7));
    assert_eq!(bus.run, run());
    assert_eq!(bus.position, [12.5, -3.0]);
    assert_eq!(bus.heading, 0.25);
    assert_eq!(bus.line, "5");
    assert_eq!(bus.destination, "Zentrum");
    assert_eq!(bus.course, schedule.stops);
    assert_eq!(sched.schedule_of(AgentId(7)), Some(&schedule));
}

#[test]
fn an_unscheduled_agent_yields_no_record() {
    let mut sched = ScheduledTraffic::default();
    sched.record_bus(AgentId(7), run(), fixture());

    let poses = [(AgentId(8), [0.0, 0.0], 0.0), (AgentId(7), [1.0, 1.0], 0.0)];
    let buses = sched.buses(&poses, 150.0);

    assert_eq!(buses.len(), 1, "only the scheduled bus has a record");
    assert_eq!(buses[0].id, AgentId(7));
    assert!(sched.schedule_of(AgentId(8)).is_none());
    assert!(sched
        .buses(&[(AgentId(8), [0.0, 0.0], 0.0)], 150.0)
        .is_empty());
}

#[test]
fn the_next_stop_index_covers_before_at_between_and_after_the_stops() {
    let mut sched = ScheduledTraffic::default();
    sched.record_bus(AgentId(1), run(), fixture());
    let next_at = |now: f64| sched.buses(&[(AgentId(1), [0.0, 0.0], 0.0)], now)[0].next_stop;

    assert_eq!(
        next_at(50.0),
        0,
        "before the first stop: the first stop is next"
    );
    assert_eq!(
        next_at(105.0),
        0,
        "standing at the first stop: still that stop"
    );
    assert_eq!(
        next_at(150.0),
        1,
        "between the first and the second: the second is next"
    );
    assert_eq!(next_at(305.0), 2, "standing at the last stop");
    assert_eq!(next_at(340.0), 3, "after the last stop: none is left");
}
