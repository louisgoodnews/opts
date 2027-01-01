//! A consist of two units (OPTS-304): the listener in the trailer is inside the vehicle, so the
//! interior sounds of the head and of the trailer are heard there, in the walking and free views.

use opts_bevy::ArticulatedChain;

use super::*;
use crate::sound_logic::Playback;

/// One interior loop at the head's origin: `[viewpoint]` 2.
const INSIDE: &str = "[sound]\nin.wav\n1\n[3d]\n0\n0\n0\n10\n[viewpoint]\n2\n";

/// Counts the emitting voices as (owned by the head's own scripts, owned by another unit).
fn heard_by_owner(app: &mut App) -> (usize, usize) {
    let mut q = app.world_mut().query::<(&PlayerVoice, &SoundEmitter)>();
    q.iter(app.world())
        .fold((0, 0), |(head, other), (voice, _)| {
            if voice.owner.is_none() {
                (head + 1, other)
            } else {
                (head, other + 1)
            }
        })
}

#[test]
fn the_interior_of_a_consist_is_heard_from_its_trailer() {
    let mut r = rig("consist", INSIDE, "{frame}\n{end}");
    let root = r.root;
    // The trailer stands 12 m behind the head: outside the head's own box, inside its own.
    let trailer = r
        .app
        .world_mut()
        .spawn((Transform::from_xyz(0.0, 0.0, -12.0), Visibility::default()))
        .id();
    r.app.world_mut().entity_mut(root).insert(ArticulatedChain {
        segments: vec![trailer],
    });
    // A trailer voice that uses the head's scripts (the trailer shares them).
    let def = Arc::new(SoundConfig::parse(INSIDE).sounds[0].clone());
    r.app.world_mut().spawn((
        PlayerVoice {
            def,
            file: r.dir.join("s.wav"),
            playback: Playback::Loop,
            was_active: false,
            owner: Some(root),
            goal: None,
            active_s: 0.0,
        },
        Transform::default(),
        ChildOf(trailer),
    ));
    let mut camera = r
        .app
        .world_mut()
        .query_filtered::<&mut Transform, With<MainCamera>>();
    camera
        .single_mut(r.app.world_mut())
        .expect("the camera")
        .translation = Vec3::new(0.0, 1.5, -12.0);
    run(&mut r.app, |a| {
        a.world()
            .try_query::<(&PlayerVoice, &SoundEmitter)>()
            .is_some_and(|mut q| q.iter(a.world()).count() >= 2)
    });
    assert_eq!(
        heard_by_owner(&mut r.app),
        (1, 1),
        "the head's interior loop and the trailer's must both sound with the listener in the trailer"
    );
}
