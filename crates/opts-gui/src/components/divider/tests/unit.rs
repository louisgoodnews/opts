//! Unit tests of `opts-gui/src/components/divider.rs`.

use super::*;

#[test]
fn test_divider_builder_spawn() {
    let mut app = App::new();
    let entity = {
        let mut commands = app.world_mut().commands();
        DividerBuilder::horizontal().spawn(&mut commands)
    };

    app.update();

    let div = app.world().get::<M3Divider>(entity);
    assert_eq!(
        div.map(|d| d.orientation),
        Some(DividerOrientation::Horizontal)
    );

    let bg = app.world().get::<BackgroundRole>(entity);
    assert_eq!(bg.map(|b| b.0), Some(ColorRole::OutlineVariant));
}
