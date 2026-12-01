//! The electrics breakdown command of the table (M-0157).

use crate::commands::{c, CommandSpec};

pub(super) const PART: &[CommandSpec] = &[c(
    "vehicle.breakdown",
    "drive",
    "The electrics breakdown of the player's vehicle (M-0157): whether the electrics are down and the distance to the next fault; with `repair` true it repairs a standing fault",
    "repair:b?",
)
.since("1.38")
.result("`{mode, failed, flag, distance_left_m}`, and `refused` (boolean) when `repair` is sent")
.doc("`mode` is the setting *Breakdowns* (`off` by default, `on`); `flag` is the value of `elec_failure_general`. `repair: true` repairs a standing fault unless the vehicle moves faster than 0.5 m/s (either direction): then `refused` is `true` and the fault stands. A repair is not yet tied to a depot (M-0158). Breakdowns are an OPTS model (`docs/src/simulation/breakdowns.md`), not OMSI values. `1001` without a player vehicle.")];
