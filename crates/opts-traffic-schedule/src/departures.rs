//! The departures of each bus stop of a map: every scheduled run that calls at the stop, by its
//! time of day and the weekdays it runs on. The scenery displays of bus stops
//! (`busstopdisplay.osc`) read their next departures from here (`GetArrBus*`).
//!
//! Built once from the map's [`Timetables`]; a run past midnight keeps its time of day (the
//! departure modulo 24 h), and the weekday is that of the run's start.

use std::collections::HashMap;

use opts_core::formats::timetable::Timetables;

use crate::{line_runs_on, tour_runs_on, DAY_S};

/// One call of a scheduled run at a stop.
#[derive(Debug, Clone, PartialEq)]
pub struct Departure {
    /// Scheduled departure from the stop, seconds of the day (0 up to 86,400).
    pub time_of_day_s: f32,
    /// Destination text of the run (the trip's title).
    pub terminus: String,
    /// Line text of the run.
    pub line: String,
    /// The weekdays the run runs on: bit `d - 1` for ISO weekday `d` (1 = Monday).
    pub days: u8,
}

/// The departures of every stop of a map, by station id.
#[derive(Debug, Clone, Default)]
pub struct StopBoards {
    by_station: HashMap<u32, Vec<Departure>>,
}

impl StopBoards {
    /// Indexes every run of `tt` at each stop it calls at.
    #[must_use]
    pub fn build(tt: &Timetables) -> Self {
        let mut by_station: HashMap<u32, Vec<Departure>> = HashMap::new();
        for (stem, line) in &tt.lines {
            for (t, tour) in line.tours.iter().enumerate() {
                let days = weekday_bits(stem, &tour.name);
                if days == 0 {
                    continue;
                }
                for r in 0..tour.trips.len() {
                    let Some(run) = tt.schedule(stem, t, r) else {
                        continue;
                    };
                    for stop in &run.stops {
                        by_station
                            .entry(stop.station_id)
                            .or_default()
                            .push(Departure {
                                time_of_day_s: (stop.departure_s as f64).rem_euclid(DAY_S) as f32,
                                terminus: run.title.clone(),
                                line: run.line.clone(),
                                days,
                            });
                    }
                }
            }
        }
        Self { by_station }
    }

    /// Stop boards from `(station, departure)` pairs (tests, tools); the list of each station is
    /// kept in the order given.
    #[must_use]
    pub fn from_departures(entries: impl IntoIterator<Item = (u32, Departure)>) -> Self {
        let mut by_station: HashMap<u32, Vec<Departure>> = HashMap::new();
        for (station, departure) in entries {
            by_station.entry(station).or_default().push(departure);
        }
        Self { by_station }
    }

    /// Whether the timetable names station `station` at all (on any day).
    #[must_use]
    pub fn knows(&self, station: u32) -> bool {
        self.by_station.contains_key(&station)
    }

    /// The next departures from `station` on ISO weekday `weekday`, from `now_s` (seconds of the
    /// day) on: at most `count`, each with its waiting time in seconds, soonest first. Empty when
    /// the timetable has none.
    #[must_use]
    pub fn next(
        &self,
        station: u32,
        now_s: f32,
        weekday: u32,
        count: usize,
    ) -> Vec<(&Departure, f32)> {
        let Some(list) = self.by_station.get(&station) else {
            return Vec::new();
        };
        let bit = 1u8 << (weekday.clamp(1, 7) - 1);
        let now = f64::from(now_s).rem_euclid(DAY_S);
        let mut waits: Vec<(&Departure, f32)> = list
            .iter()
            .filter(|d| d.days & bit != 0)
            .map(|d| {
                let wait = (f64::from(d.time_of_day_s) - now).rem_euclid(DAY_S);
                (d, wait as f32)
            })
            .collect();
        waits.sort_by(|a, b| a.1.total_cmp(&b.1));
        waits.truncate(count);
        waits
    }
}

/// The weekdays of a tour (bit `d - 1` for ISO weekday `d`), from its line file and its name.
fn weekday_bits(stem: &str, tour_name: &str) -> u8 {
    (1..=7u32)
        .filter(|&d| line_runs_on(stem, d) && tour_runs_on(tour_name, d))
        .fold(0, |acc, d| acc | (1 << (d - 1)))
}

#[cfg(test)]
#[path = "departures/tests/unit.rs"]
mod tests;
