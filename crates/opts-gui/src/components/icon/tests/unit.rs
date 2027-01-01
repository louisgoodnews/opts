//! Unit tests of `opts-gui/src/components/icon.rs`.

use super::*;

#[test]
fn test_icon_builder_spawn() {
    let mut app = App::new();
    let entity = {
        let mut commands = app.world_mut().commands();
        IconBuilder::new(Handle::default())
            .with_size(IconSize::Large)
            .with_color(ColorRole::Primary)
            .spawn(&mut commands)
    };

    app.update();

    let icon = app.world().get::<M3Icon>(entity);
    assert_eq!(icon.map(|i| i.size), Some(IconSize::Large));

    let fg = app.world().get::<ForegroundRole>(entity);
    assert_eq!(fg.map(|f| f.0), Some(ColorRole::Primary));
}
