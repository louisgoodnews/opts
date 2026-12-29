//! Handlers of the control protocol, one module per capability group.

pub mod batch;
pub mod debug;
pub mod input;
pub mod meta;
pub mod output;
pub mod query;
pub mod reload;
pub mod scene;
pub mod sim;
pub mod zones;

use super::state::ControlRegistry;

/// Registers every handler implemented by `opts-bevy`. Game-specific methods are added by `opts-game`.
pub fn register_all(registry: &mut ControlRegistry) {
    meta::register(registry);
    query::register(registry);
    input::register(registry);
    sim::register(registry);
    scene::register(registry);
    output::register(registry);
    reload::register(registry);
    batch::register(registry);
    debug::register(registry);
    zones::register(registry);
    crate::capture::register(registry);
}
