//! Unit tests of the host's event handling: the drained events and the event log (OPTS-366).

use opts_bevy::bevy::ecs::system::RunSystemOnce;
use opts_traffic::{
    EventLogConfig, EventPayload, EventReader, EventRecord, IdmParams, LaneId, ReadError, StopPoint,
};

use super::super::response::INCIDENT_STATION;
use super::*;

#[path = "retire.rs"]
mod retire;

const SEED: u64 = 11;

fn graph() -> LaneGraph {
    let lane = LaneSegment::straight(DVec2::ZERO, 0.0, 400.0, LaneKind::Road);
    LaneGraph::build(&[lane], &ConnectParams::default())
}

/// Adds a vehicle that stops at `station`, 100 m along the lane.
fn add_bus(world: &mut TrafficWorld, station: u32) -> AgentId {
    let id = world.spawn(LaneId(0), 0.0, 8.0, IdmParams::default());
    let id = id.unwrap();
    world.push_stop(id, StopPoint::new(station, LaneId(0), 100.0, 20.0, 0.0));
    id
}

/// World 1 of session 1 with one vehicle bound for `station`.
fn traffic(station: u32) -> (TrafficWorld, AgentId) {
    let config = EventLogConfig::new(1, 1).unwrap();
    let mut world = TrafficWorld::with_event_log(graph(), SEED, config);
    let id = add_bus(&mut world, station);
    (world, id)
}

fn state(world: TrafficWorld) -> TrafficState {
    TrafficState {
        world,
        ..TrafficState::default()
    }
}

/// Runs the host's step and event handling for 25 s, two substeps a frame.
fn drive(
    mut state: ResMut<TrafficState>,
    mut sched: ResMut<ScheduledTraffic>,
    mut incidents: ResMut<super::super::IncidentQueue>,
) {
    for _ in 0..125 {
        for _ in 0..2 {
            state.world.step(0.1);
        }
        handle_events(&mut state, &mut sched, &mut incidents);
    }
}

/// A Bevy world with the traffic resources around `traffic`.
fn host(traffic: TrafficWorld) -> World {
    let mut app = World::new();
    app.insert_resource(state(traffic));
    app.init_resource::<ScheduledTraffic>();
    app.init_resource::<super::super::IncidentQueue>();
    app
}

/// What a system sees that reads with `reader` after the events were drained.
fn read_as_system(app: &mut World, mut reader: EventReader) -> Vec<EventRecord> {
    let system = move |state: Res<TrafficState>| -> Vec<EventRecord> {
        let log = state.event_log();
        log.read(&mut reader).unwrap().cloned().collect()
    };
    app.run_system_once(system).unwrap()
}

#[test]
fn a_bevy_system_reads_the_records_of_a_headless_run() {
    let (mut headless, _) = traffic(7);
    let mut reader = headless.event_log().reader();
    for _ in 0..250 {
        headless.step(0.1);
    }
    let want: Vec<_> = headless.event_log().read(&mut reader).unwrap().collect();

    let mut app = host(traffic(7).0);
    let readers = [(); 2].map(|()| app.resource::<TrafficState>().event_log().reader());
    app.run_system_once(drive).unwrap();
    for reader in readers {
        let seen = read_as_system(&mut app, reader);
        assert_eq!(seen.len(), 1);
        assert_eq!(seen.iter().collect::<Vec<_>>(), want);
    }
    // The schedule got its events from the drain as before.
    assert_eq!(app.resource::<ScheduledTraffic>().stats.arrivals, 1);
}

#[test]
fn an_arrival_at_an_incident_is_published_with_its_sentinel_station() {
    let (world, id) = traffic(INCIDENT_STATION);
    let mut app = host(world);
    let reader = app.resource::<TrafficState>().event_log().reader();
    app.run_system_once(drive).unwrap();
    let seen = read_as_system(&mut app, reader);
    let EventPayload::ArrivedAtStop(a) = seen[0].payload;
    assert_eq!((seen.len(), a.id, a.station), (1, id, INCIDENT_STATION));
}

#[test]
fn a_new_session_keeps_the_world_and_the_readers_place() {
    let mut state = state(traffic(7).0);
    let mut reader = state.event_log().reader();
    let mut ids = Vec::new();
    for session in 0..2 {
        for _ in 0..250 {
            state.world.step(0.1);
        }
        if session == 1 {
            // The reset and the new graph each started an epoch.
            let told = state.event_log().read(&mut reader).err();
            assert_eq!(told, Some(ReadError::EpochChanged { from: 0, to: 2 }));
        }
        let seen = state.event_log().read(&mut reader).unwrap();
        ids.extend(seen.map(EventRecord::identity));
        state.start_session();
        assert!(state.agents().is_empty() && state.lane_graph().is_empty());
        state.world.replace_graph(graph());
        add_bus(&mut state.world, 7);
    }
    let [a, b] = ids[..] else {
        panic!("one arrival a session: {ids:?}");
    };
    assert_eq!((a.world_id, a.seq, a.source), (b.world_id, b.seq, b.source));
    assert_eq!((a.session_id, b.session_id), (1, 2));
    assert!(a.epoch < b.epoch);
}

#[test]
fn two_traffic_states_are_different_worlds() {
    let (a, b) = (TrafficState::default(), TrafficState::default());
    assert_ne!(a.event_log().world_id(), b.event_log().world_id());
}
