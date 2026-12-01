//! Where a passenger who boards a bus with a run gets off (M-0154): at a later stop of the run,
//! drawn evenly, so the rider is carried to a stop the run names instead of for a count of stops.
//! A free drive, a bus at the last stop of its run and a stop the run does not name keep the ride
//! length of [`opts_sim::passengers::PassengerSim::arrive_at_stop`].

use opts_bevy::route::VehicleRoute;
use opts_core::formats::timetable::ScheduledStop;
use opts_sim::passengers::{Destination, Rng};

use super::rig::PassengerRig;
use crate::route_progress::reached_stop;

/// The index in the run of the stop with `station` that the bus has reached, given the `current`
/// index: the current stop, or a stop the run reaches next (see [`reached_stop`]). `None` when the
/// station is not in the run.
#[must_use]
pub(super) fn arrival_index(
    stops: &[ScheduledStop],
    current: usize,
    station: u64,
) -> Option<usize> {
    match stops.get(current) {
        Some(s) if u64::from(s.station_id) == station => Some(current),
        _ => reached_stop(stops, current, station),
    }
}

/// The run the bus has reached at the stop with `station`: the index of the stop and the number of
/// stops of the run. `None` without a schedule or when the station is not in the run.
#[must_use]
pub(super) fn arrival_run(
    route: Option<&VehicleRoute>,
    station: Option<u64>,
) -> Option<(usize, usize)> {
    let station = station?;
    route?.handle.with(|s| {
        let sc = s.schedule.as_ref()?;
        Some((
            arrival_index(&sc.stops, s.stop_index, station)?,
            sc.stops.len(),
        ))
    })
}

/// The stop of the run a passenger who boards at stop `here` of `len` stops gets off at: a later
/// stop, drawn evenly. `None` at the run's last stop, where the ride length applies.
#[must_use]
pub(super) fn alight_index(here: usize, len: usize, rng: &mut Rng) -> Option<usize> {
    let later = len.saturating_sub(here + 1);
    if later == 0 {
        return None;
    }
    let k = ((rng.next_f32() * later as f32) as usize).min(later - 1);
    Some(here + 1 + k)
}

/// Boards a passenger through the simulation's doors (`board_to`) and, when the bus has a run,
/// sets the stop of the run they get off at.
pub(super) fn board_passenger(
    rig: &mut PassengerRig,
    (age, stops, entry): (u32, u32, usize),
    dest: Option<Destination>,
) -> Option<u32> {
    let id = rig.sim.board_to(age, stops, entry, dest)?;
    if let Some((here, len)) = rig.sim.run() {
        if let Some(stop) = alight_index(here, len, &mut rig.rng) {
            rig.sim.set_alight(id, stop);
        }
    }
    Some(id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use opts_sim::passengers::Rng;

    fn stops(ids: &[u32]) -> Vec<ScheduledStop> {
        ids.iter()
            .map(|&station_id| ScheduledStop {
                station_id,
                name: String::new(),
                arrival_s: 0.0,
                departure_s: 0.0,
                distance_m: None,
            })
            .collect()
    }

    #[test]
    fn the_arrival_is_the_current_stop_or_one_the_run_reaches_next() {
        let run = stops(&[7, 8, 9]);
        assert_eq!(arrival_index(&run, 0, 7), Some(0));
        assert_eq!(arrival_index(&run, 0, 8), Some(1));
        assert_eq!(arrival_index(&run, 1, 8), Some(1));
        assert_eq!(arrival_index(&run, 1, 9), Some(2));
        assert_eq!(arrival_index(&run, 1, 99), None, "not in the run");
    }

    #[test]
    fn a_passenger_alights_later_in_the_run_and_never_at_its_last_stop() {
        let mut rng = Rng::new(3);
        for _ in 0..50 {
            let stop = alight_index(0, 3, &mut rng).expect("two later stops");
            assert!(stop == 1 || stop == 2);
        }
        assert_eq!(alight_index(1, 3, &mut rng), Some(2));
        assert_eq!(
            alight_index(2, 3, &mut rng),
            None,
            "the last stop has none after it"
        );
    }
}
