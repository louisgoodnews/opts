//! The `GetArrBus*` callbacks of a bus stop's display script (`busstopdisplay.osc`): the next
//! departures from the stop, read from the map's timetable ([`StopBoards`]) at the scene clock.
//!
//! The argument is the position in the list of next departures (0 is the soonest). The script
//! reads the line and the terminus as text and the time to the bus in whole minutes. Where the
//! timetable has no departure for the position, the text is [`DEFAULT_TEXT`] and the time 0.

use std::sync::{Arc, Mutex};

use opts_sim::script::{ExternalHandler, Stacks};
use opts_traffic_schedule::StopBoards;

/// The text a display shows where no departure is known.
pub const DEFAULT_TEXT: &str = "--";

/// The scene clock a stop's display reads: seconds of the day and the ISO weekday. The scenery
/// object writes it each tick ([`crate::scenery_runtime::SceneryScripts`]).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct StopClock {
    /// Seconds of the day.
    pub time_s: f32,
    /// ISO weekday, 1 = Monday.
    pub weekday: u32,
}

/// What a stop's display needs: the station id of the stop, the departures and the clock.
#[derive(Debug, Clone)]
pub struct StopBoardContext {
    /// Station id the stop's object carries (its `ID code`).
    pub station: u32,
    /// The map's departures.
    pub boards: Arc<StopBoards>,
    /// The clock, shared with the object's script engine.
    pub clock: Arc<Mutex<StopClock>>,
}

/// The callback handler of a bus stop's script engine.
#[must_use]
pub fn stop_board_callbacks(ctx: StopBoardContext) -> ExternalHandler {
    Box::new(move |name, st: &mut Stacks| {
        if !matches!(
            name,
            "getarrbusline" | "getarrbusterminus" | "getarrbustimediff"
        ) {
            return false;
        }
        let index = st.numbers.pop().unwrap_or(0.0).max(0.0) as usize;
        let clock = ctx.clock.lock().map(|c| *c).unwrap_or_default();
        let next = ctx
            .boards
            .next(ctx.station, clock.time_s, clock.weekday, index + 1);
        let departure = next.get(index);
        match name {
            "getarrbusline" => st
                .strings
                .push(departure.map_or(DEFAULT_TEXT.to_string(), |(d, _)| d.line.clone())),
            "getarrbusterminus" => st
                .strings
                .push(departure.map_or(DEFAULT_TEXT.to_string(), |(d, _)| d.terminus.clone())),
            _ => st
                .numbers
                .push(departure.map_or(0.0, |(_, wait)| (wait / 60.0).floor())),
        }
        true
    })
}

#[cfg(test)]
#[path = "stop_board/tests/unit.rs"]
mod tests;
