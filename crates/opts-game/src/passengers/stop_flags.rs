//! The exit flags the scripts read when a rider wants a stop (the stop request, M-0153).

/// The exit flags the scripts read (`PAX_Exit<n>_Req`): somebody waits at the door, or a rider wants
/// that exit for the next stop. A stop request counts only while the bus is on the move: at the
/// stop it is met, and the scripts clear the lamp when the door opens.
#[must_use]
pub fn exit_flags(waiting: Vec<bool>, wanted: Vec<bool>, at_stop: bool) -> Vec<bool> {
    waiting
        .into_iter()
        .enumerate()
        .map(|(i, w)| w || (!at_stop && wanted.get(i).copied().unwrap_or(false)))
        .collect()
}

#[cfg(test)]
#[path = "stop_flags/tests/unit.rs"]
mod tests;
