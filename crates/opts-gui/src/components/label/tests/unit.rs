//! Unit tests of `opts-gui/src/components/label.rs`.

use super::*;

#[test]
fn test_label_builder_spawn() {
    let mut app = App::new();
    let entity = {
        let mut commands = app.world_mut().commands();
        LabelBuilder::new("Berlin")
            .with_style(TypeScale::TitleLarge)
            .with_color(ColorRole::Primary)
            .spawn(&mut commands)
    };

    app.update();

    let style = app.world().get::<TypeStyleToken>(entity);
    assert_eq!(style.map(|s| s.0), Some(TypeScale::TitleLarge));

    let fg = app.world().get::<ForegroundRole>(entity);
    assert_eq!(fg.map(|f| f.0), Some(ColorRole::Primary));
}
