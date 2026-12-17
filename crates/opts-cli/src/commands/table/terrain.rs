//! Ground commands of the table, in protocol order.

use crate::commands::{c, CommandSpec};

pub(super) const PART: &[CommandSpec] = &[c(
    "terrain.height",
    "drive",
    "The ground height under the player's vehicle along its heading: samples every 5 m out to `span` on each side, and the grade (positive uphill) between the two ends",
    "span:f?",
).read_only()
.since("1.39")
.result("`{position: [x, y], heading_deg, elevation_z, span_m, height_here_m, grade_percent, samples: [{offset_m, height_m}]}`; a `height_m` or the `grade_percent` is `null` where the ground index has no ground")
.doc("Read from the game's ground index, the same one the wheels stand on, at the vehicle's OMSI position (`position`) and heading. `span` (default 20, from 5 to 200 m) is the distance sampled on each side. `offset_m` is negative behind the vehicle, positive in front. `grade_percent` is the height difference between the two ends over their distance, so it is the road's grade along the heading. `1001` (not ready) without a player vehicle, and also while the ground index is not loaded.")];
