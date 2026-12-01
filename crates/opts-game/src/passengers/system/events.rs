//! Hands the simulation's events of the player's vehicle to the feed, with the greeting of each
//! boarding when the audio is there.

use bevy::math::Affine3A;

use super::PassengerEnv;
use crate::passengers::{feed, rig::PassengerRig};

/// Applies the simulation's events, with a greeting for each boarding when the audio is there.
pub(super) fn apply_events(
    rig: &mut PassengerRig,
    frames: &[Affine3A],
    to_world: Affine3A,
    e: &mut PassengerEnv<'_, '_>,
) {
    let mut greeter = match (e.clips.as_deref_mut(), e.clip_assets.as_deref_mut()) {
        (Some(clips), Some(assets)) => Some(crate::passengers::greeting::Greeter { clips, assets }),
        _ => None,
    };
    feed::apply_sim_events(
        rig,
        frames,
        to_world,
        &mut e.commands,
        &mut e.transforms,
        greeter.as_mut(),
    );
}
