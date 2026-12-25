//! The options `opts-game` sets on a job from the settings, before the first tile is read.

use super::*;

impl WorldLoadJob {
    /// Sets the OMSI-to-PBR material mapping the job's materials are built with (M-0122).
    /// `opts-game` sets it from the settings before the first tile is read.
    pub fn set_material_model(&mut self, model: opts_bevy::MaterialModel) {
        self.cache.material_model = model;
    }

    /// Sets whether the tiles of this job merge their static scenery (`graphics.static_merging`).
    /// `opts-game` sets it from the settings before the first tile is read.
    pub fn set_static_merging(&mut self, on: bool) {
        self.cache.set_static_merging(on);
    }
}
