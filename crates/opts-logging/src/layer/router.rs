//! Subsystem definitions and routing filters for directed log dispatch.

use crate::config::LevelSpec;
use tracing_subscriber::filter::Targets;

/// Description of a target subsystem and its output file.
#[derive(Debug, Clone, Copy)]
pub struct SubsystemRoute {
    /// Base file name for this subsystem (e.g. "opts-core.log").
    pub file_name: &'static str,
    /// Target module prefixes routed to this file.
    pub target_prefixes: &'static [&'static str],
}

/// Known subsystem routes configured in the OPTS architecture.
pub const SUBSYSTEM_ROUTES: &[SubsystemRoute] = &[
    SubsystemRoute {
        file_name: "opts-core.log",
        target_prefixes: &["opts_core"],
    },
    SubsystemRoute {
        file_name: "opts-sim.log",
        target_prefixes: &["opts_sim"],
    },
    SubsystemRoute {
        file_name: "opts-bevy.log",
        target_prefixes: &["opts_bevy", "wgpu", "naga", "bevy_render"],
    },
    SubsystemRoute {
        file_name: "opts-gui.log",
        target_prefixes: &["opts_gui"],
    },
    SubsystemRoute {
        file_name: "opts-game.log",
        target_prefixes: &["opts_game"],
    },
    SubsystemRoute {
        file_name: "opts-tools.log",
        target_prefixes: &["opts_tools", "opts"],
    },
];

/// Builds the [`Targets`] filter of one subsystem file: its prefixes at the level the setting gives
/// them, and the directives that fall under them.
pub fn build_subsystem_filter(route: &SubsystemRoute, spec: &LevelSpec) -> Targets {
    spec.route_filter(route.target_prefixes)
}
