//! Charging what a tile build spawned to the frame's entity cap (OPTS-157).

use super::*;

impl TileBuild {
    /// Charges to `budget` the children and model parts spawned since the last charge.
    pub(super) fn charge_spawned(&mut self, job: &mut WorldLoadJob, budget: &mut FrameBudget) {
        let parts = std::mem::take(&mut job.parts_spawned);
        budget.charge(self.children.len() - self.charged + parts);
        self.charged = self.children.len();
    }
}
