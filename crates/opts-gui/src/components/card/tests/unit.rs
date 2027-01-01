//! Unit tests of `opts-gui/src/components/card.rs`.

use super::*;

#[test]
fn test_card_builder_spawn() {
    let mut app = App::new();
    let entity = {
        let mut commands = app.world_mut().commands();
        CardBuilder::outlined().spawn(&mut commands)
    };

    app.update();

    let card = app.world().get::<M3Card>(entity);
    assert_eq!(card.map(|c| c.variant), Some(CardVariant::Outlined));

    let border = app.world().get::<BorderRole>(entity);
    assert_eq!(border.map(|b| b.0), Some(ColorRole::OutlineVariant));
}
