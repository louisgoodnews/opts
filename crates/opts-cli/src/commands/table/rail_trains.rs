//! Rail commands of the table that read the AI rail vehicles, in protocol order.

use crate::commands::{c, CommandSpec};

pub(super) const PART: &[CommandSpec] = &[c(
    "rail.trains",
    "drive",
    "The AI rail vehicles on the network: lane, distance along it, direction, speed, the lanes still ahead and whether each drives a timetable run",
    "",
).read_only()
.since("1.40")
.result("`{count, trains: [{lane, s, dir, speed, scheduled, route}]}`")
.doc("Every AI rail vehicle the game has spawned, unscheduled and timetabled; the cyclists of the bike pool are not listed. `lane` is the rail lane's id in the network built for the loaded tiles, `s` the distance along it (m), `dir` `1` or `-1` the direction of travel, `route` the lanes still ahead in order. Read-only; see `docs/src/simulation/rail-vehicles.md`.")];
