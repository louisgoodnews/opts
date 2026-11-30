//! The scheduled buses as data: the record the maps and the hover read, built from the
//! timetable each vehicle keeps.

use opts_traffic::AgentId;

use super::super::run_schedule::RunRef;
use super::ScheduledTraffic;

/// A scheduled AI bus as the maps and the hover see it: plain data, no Bevy types.
#[derive(Debug, Clone, PartialEq)]
pub struct ScheduledBus {
    /// The engine's id of the vehicle: the key a pick uses.
    pub id: AgentId,
    /// The run the bus drives.
    pub run: RunRef,
    /// World position of the bus (session frame, m; `[x, y]` as the maps use it).
    pub position: [f64; 2],
    /// Compass heading of the bus (rad).
    pub heading: f64,
    /// Line text of the run.
    pub line: String,
    /// Destination text of the run.
    pub destination: String,
    /// The course: the stops of the run in running order, with their scheduled times.
    pub course: Vec<opts_core::formats::timetable::ScheduledStop>,
    /// Index into `course` of the stop the bus is at or heading to; `course.len()` once none is left.
    pub next_stop: usize,
}

/// The first stop of `schedule` the bus has not yet left at clock `now` (s after midnight).
fn next_stop_index(schedule: &opts_core::formats::timetable::ActiveSchedule, now: f64) -> usize {
    schedule
        .stops
        .iter()
        .position(|s| f64::from(s.departure_s) > now)
        .unwrap_or(schedule.stops.len())
}

impl ScheduledTraffic {
    /// The scheduled buses among `poses` (id, position, heading of each vehicle on the lanes) at
    /// clock `now` (s after midnight). Vehicles that are not scheduled give no record.
    #[must_use]
    pub fn buses(&self, poses: &[(AgentId, [f64; 2], f64)], now: f64) -> Vec<ScheduledBus> {
        poses
            .iter()
            .filter_map(|&(id, position, heading)| {
                let schedule = self.schedules.get(&id)?;
                let run = self.agent_run.get(&id)?;
                Some(ScheduledBus {
                    id,
                    run: run.clone(),
                    position,
                    heading,
                    line: schedule.line.clone(),
                    destination: schedule.title.clone(),
                    course: schedule.stops.clone(),
                    next_stop: next_stop_index(schedule, now),
                })
            })
            .collect()
    }
}
