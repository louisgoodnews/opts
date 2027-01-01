//! Unit tests of `opts-bevy/src/capture/metadata.rs`.

use super::*;

#[test]
fn metadata_carries_sim_time_frame_and_hook_keys() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins);
    app.world_mut().init_resource::<ControlState>();
    app.world_mut().resource_mut::<ControlState>().frame = 42;
    app.world_mut()
        .insert_resource(CaptureMetaHooks(vec![|_, m| {
            m.insert("tile".into(), json!([3, 4]));
        }]));
    app.update();
    let m = collect(
        app.world_mut(),
        Subject {
            kind: "screenshot",
            file: "a.png",
            width: 64,
            height: 48,
            format: "png",
        },
    );
    assert_eq!(m["schema"], 1);
    assert_eq!(m["frame"], 42);
    assert!(m["sim_time"].is_number(), "{m:?}");
    assert_eq!(m["width"], 64);
    assert_eq!(m["tile"], json!([3, 4]));
    assert!(!m.contains_key("hardware"), "no hardware data, ever");
}
