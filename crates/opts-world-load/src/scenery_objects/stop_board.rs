//! The display of a bus stop: the stop's station id and the map's departures, for the script
//! engine of the stop's object (`GetArrBus*`, `busstopdisplay.osc`).

use super::*;

use opts_bevy::host_callbacks::stop_board::{StopBoardContext, StopClock};
use opts_traffic_schedule::StopBoards;

impl WorldLoadJob {
    /// The departures of the map's bus stops, indexed on the first call and shared; `None` when
    /// the map has no timetable.
    pub(crate) fn stop_boards(&mut self) -> Option<Arc<StopBoards>> {
        let tt = self.timetables()?;
        self.stop_boards
            .get_or_insert_with(|| Some(Arc::new(StopBoards::build(&tt))))
            .clone()
    }

    /// The display context of a scripted bus stop object: its ID code is the station id. `None`
    /// for an object that is not a bus stop, or for a map without a timetable.
    pub(crate) fn stop_board_for(
        &mut self,
        sco: &SceneryObject,
        obj: &MapObjectInstance,
    ) -> Option<StopBoardContext> {
        if !sco.bus_stop {
            return None;
        }
        let station = u32::try_from(obj.id_code).ok()?;
        let boards = self.stop_boards()?;
        Some(StopBoardContext {
            station,
            boards,
            clock: Arc::new(Mutex::new(StopClock::default())),
        })
    }
}
