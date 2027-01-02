//! The horn and the cabin filter (OPTS-296).

use bevy::prelude::*;
use opts_bevy::audio::SoundEmitter;
use opts_bevy::{AiVariables, CameraMode, CameraState, MainCamera};

use super::*;
use crate::sound_logic::CabinFilter;

/// A 400-sample mono 16-bit WAV file.
fn wav() -> Vec<u8> {
    let data: Vec<u8> = (0..400i16).flat_map(|i| (i * 40).to_le_bytes()).collect();
    let mut b = b"RIFF".to_vec();
    b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt \x10\0\0\0\x01\0\x01\0\x22\x56\0\0\x44\xac\0\0\x02\0\x10\0data");
    b.extend_from_slice(&(data.len() as u32).to_le_bytes());
    b.extend_from_slice(&data);
    b
}

/// The gain of the horn one-shot of an AI vehicle in the camera `mode`, with the filter at 0.25.
fn horn_gain(mode: CameraMode) -> f32 {
    let dir = std::env::current_exe()
        .expect("exe")
        .with_file_name("test-scratch")
        .join(format!("opts-horn-{mode:?}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("dir");
    let file = dir.join("horn.wav");
    std::fs::write(&file, wav()).expect("write");
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        bevy::transform::TransformPlugin,
    ))
    .add_plugins(opts_bevy::audio::OptsAudioPlugin)
    .init_resource::<ClipLoader>()
    .init_resource::<AiAudioStats>()
    .insert_resource(CabinFilter { gain: 0.25 })
    .insert_resource(CameraState {
        mode,
        ..Default::default()
    })
    .add_systems(
        Update,
        (crate::audio_content::poll_clip_loader, fire_ai_events).chain(),
    );
    app.world_mut()
        .spawn((MainCamera, Transform::from_xyz(0.0, 1.5, 0.0)));
    let def = cfg("[sound]\nhorn.wav\n1\n[3d]\n0\n0\n0\n50\n[trigger]\nev_ai_horn\n")
        .sounds
        .remove(0);
    let vehicle = app
        .world_mut()
        .spawn((
            AiEvents::default(),
            AiVariables::default(),
            Transform::default(),
        ))
        .id();
    app.world_mut().spawn((
        AiEventVoice {
            def: Arc::new(def),
            file,
        },
        Transform::default(),
        ChildOf(vehicle),
    ));
    let mut gain = None;
    for _ in 0..300 {
        app.world_mut()
            .get_mut::<AiEvents>(vehicle)
            .expect("events")
            .0
            .push("ev_ai_horn".into());
        app.update();
        let mut q = app.world_mut().query::<&SoundEmitter>();
        gain = q.iter(app.world()).next().map(|e| e.gain);
        if gain.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let _ = std::fs::remove_dir_all(&dir);
    gain.expect("the horn one-shot started")
}

#[test]
fn the_horn_is_filtered_in_the_cabin_only() {
    assert!((horn_gain(CameraMode::Cockpit) - 0.25).abs() < 1e-6);
    assert!((horn_gain(CameraMode::External) - 1.0).abs() < 1e-6);
}
