//! The greeting of a boarding passenger (M-0159, decision 0020).
//!
//! A boarding plays one greeting as a one-shot through the audio engine: the clip the pack's
//! voice folder gives ([`pick`]), read from the user's installation at runtime, or a cue made in
//! this repository when the pack has no voice, the installation is not found or the clip cannot
//! be read. Without an audio output the engine keeps the emitter silent.

pub mod pick;

use bevy::prelude::*;
use opts_bevy::audio::{Distance, PcmClip, SoundBus, SoundEmitter};

use crate::audio_content::ClipCache;
use pick::Greeting;

/// Reference distance (m) for spatial greeting playback (decision 0088).
pub const GREETING_REF_DISTANCE_M: f32 = 1.0;
/// Maximum audible distance (m) for spatial greeting playback (decision 0088).
pub const GREETING_MAX_DISTANCE_M: f32 = 41.0;

/// The cue: a short tone at this frequency, length and sample rate (made here, not an asset).
const CUE_HZ: f32 = 660.0;
const CUE_SECONDS: f32 = 0.2;
const CUE_RATE: u32 = 22_050;

/// What a greeting needs: the decoded clips and the clip assets.
pub struct Greeter<'a> {
    /// Decoded installation files (one handle per file).
    pub clips: &'a mut ClipCache,
    /// The clip assets the handles live in.
    pub assets: &'a mut Assets<PcmClip>,
}

impl Greeter<'_> {
    /// Starts one spatial greeting at `at` for a boarding with the pack's `voice`.
    /// Returns what was played.
    pub fn greet(&mut self, commands: &mut Commands, voice: Option<&str>, at: Vec3) -> Greeting {
        let picked = pick::pick(crate::omsi_root::known_omsi_root().as_deref(), voice);
        let clip = match &picked {
            Greeting::Clip(path) => self.clips.clip(path, self.assets).ok(),
            Greeting::Cue => None,
        };
        let played = if clip.is_some() {
            picked
        } else {
            Greeting::Cue
        };
        let clip = clip.unwrap_or_else(|| {
            self.assets
                .add(PcmClip::tone(CUE_HZ, CUE_SECONDS, CUE_RATE))
        });
        commands.spawn((
            SoundEmitter::new(clip, SoundBus::Effects).spatial(Distance::new(
                GREETING_REF_DISTANCE_M,
                GREETING_MAX_DISTANCE_M,
            )),
            Transform::from_translation(at),
        ));
        played
    }
}
