//! A `.sco` scenery object as the traffic and the overview read it, converted once per file.

use opts_core::formats::scenery::SceneryObject;
use opts_traffic::input::{LightGroupInput, ScoPathInput};

use super::{light_groups, sco_paths};

/// The parts of a `.sco` object the traffic and the overview read.
#[derive(Debug, Clone, PartialEq)]
pub struct SceneryInput {
    /// The `[path]` records.
    pub paths: Vec<ScoPathInput>,
    /// The traffic-light groups.
    pub lights: Vec<LightGroupInput>,
    /// Whether the object is stored at absolute height (its base is not raised by the terrain).
    pub absolute_height: bool,
    /// Whether the object is a bus stop.
    pub bus_stop: bool,
}

/// The traffic and overview parts of a parsed `.sco` object.
#[must_use]
pub fn scenery_input(sco: &SceneryObject) -> SceneryInput {
    SceneryInput {
        paths: sco_paths(&sco.paths),
        lights: light_groups(&sco.traffic_light_groups),
        absolute_height: sco.has_absolute_height(),
        bus_stop: sco.bus_stop,
    }
}
