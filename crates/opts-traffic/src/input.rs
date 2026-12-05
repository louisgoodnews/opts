//! Plain inputs of the traffic crate: the parts of a map tile the lane builder reads, the path and
//! light data of the files those tiles name, and the stations of a timetable trip.
//!
//! The crate takes these structs and no OMSI type. The composition root (`opts-world-load`) and
//! the tools convert the parsed OMSI data into them (ADR-0014 amendment, decision 0055).

mod course;
mod paths;
mod tile;

pub use course::{LinkEntry, LinkInput, StationStop, TrackEntry, TripInput, TripTables};
pub use paths::{
    LightGroupInput, LightPhaseInput, LightProgramInput, ScoPathInput, SplinePathInput,
};
pub use tile::{ObjectInput, RuleInput, RuleKind, RuleOwner, SplineInput, TileInput};
