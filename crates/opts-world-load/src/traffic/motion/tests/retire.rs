//! Retirement of a scheduled vehicle at the last stop of its run.

use super::*;

/// Station of a stop, metres along the lane and dwell (s).
type Stop = (u32, f64, f64);

/// What happened to the vehicle of [`run`], on the world's clock.
struct Seen {
    /// Arrivals: station and time.
    arrivals: Vec<(u32, f64)>,
    /// The first frame without the vehicle.
    gone_at: Option<f64>,
}

/// Runs the host's event handling and retirement, without a camera, for 60 s with a vehicle that
/// serves `stops`. It drives a run of the timetable when `scheduled`.
fn run(stops: &[Stop], scheduled: bool) -> Seen {
    let config = EventLogConfig::new(1, 1).unwrap();
    let mut world = TrafficWorld::with_event_log(graph(), SEED, config);
    let id = world.spawn(LaneId(0), 0.0, 8.0, IdmParams::default());
    let id = id.unwrap();
    for &(station, s, dwell) in stops {
        world.push_stop(id, StopPoint::new(station, LaneId(0), s, dwell, 0.0));
    }
    let mut app = host(world);
    if scheduled {
        record_run(&mut app.resource_mut::<ScheduledTraffic>(), id);
    }
    let mut reader = app.resource::<TrafficState>().event_log().reader();
    let gone_at = app.run_system_once(retire_frames).unwrap();
    let state = app.resource::<TrafficState>();
    let records = state.event_log().read(&mut reader).unwrap();
    let arrivals = records.map(|r| {
        let EventPayload::ArrivedAtStop(a) = r.payload;
        (a.station, a.clock)
    });
    Seen {
        arrivals: arrivals.collect(),
        gone_at,
    }
}

fn record_run(sched: &mut ScheduledTraffic, id: AgentId) {
    let run = RunRef {
        line_file: "1".into(),
        tour: 0,
        run: 0,
    };
    let schedule = opts_core::formats::timetable::ActiveSchedule {
        line_file: "1".into(),
        tour: "1".into(),
        trip: "1".into(),
        title: String::new(),
        line: "1".into(),
        start_s: 0.0,
        stops: Vec::new(),
    };
    sched.record_bus(id, run, schedule);
}

/// 60 s of frames of 0.2 s; returns when the last vehicle disappeared.
fn retire_frames(
    mut state: ResMut<TrafficState>,
    mut sched: ResMut<ScheduledTraffic>,
    mut incidents: ResMut<super::super::super::IncidentQueue>,
    camera: Query<&GlobalTransform, With<opts_bevy::MainCamera>>,
) -> Option<f64> {
    for _ in 0..300 {
        for _ in 0..2 {
            state.world.step(0.1);
        }
        handle_events(&mut state, &mut sched, &mut incidents);
        retire_scheduled(&mut state, &mut sched, &camera);
        if state.agents().is_empty() {
            return Some(state.world.clock());
        }
    }
    None
}

#[test]
fn an_arrival_at_the_last_stop_retires_a_scheduled_vehicle_after_the_delay() {
    let seen = run(&[(7, 100.0, 45.0)], true);
    let [(7, arrived)] = seen.arrivals[..] else {
        panic!("one arrival at station 7: {:?}", seen.arrivals);
    };
    let waited = seen.gone_at.unwrap() - arrived;
    assert!(
        (RETIRE_AFTER_S - 1e-6..RETIRE_AFTER_S + 0.2).contains(&waited),
        "removed in the first frame after the delay, not after {waited} s"
    );
}

#[test]
fn a_vehicle_with_a_further_stop_is_retired_only_at_the_last_one() {
    // It dwells at the first stop for longer than the delay of a retirement.
    let seen = run(&[(7, 100.0, 15.0), (8, 200.0, 45.0)], true);
    let [(7, first), (8, last)] = seen.arrivals[..] else {
        panic!("one arrival at each stop: {:?}", seen.arrivals);
    };
    assert!(last - first > 15.0);
    let waited = seen.gone_at.unwrap() - last;
    assert!((RETIRE_AFTER_S - 1e-6..RETIRE_AFTER_S + 0.2).contains(&waited));
}

#[test]
fn an_unscheduled_vehicle_is_not_retired_at_its_last_stop() {
    let seen = run(&[(7, 100.0, 45.0)], false);
    assert_eq!(seen.arrivals.len(), 1);
    assert_eq!(seen.gone_at, None);
}
