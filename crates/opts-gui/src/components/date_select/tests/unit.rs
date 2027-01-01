//! Unit tests of `opts-gui/src/components/date_select.rs`.

use super::*;

#[test]
fn test_date_select_event_emission() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<DateSelected>()
        .add_systems(Update, date_select_system);

    let entity = {
        let mut commands = app.world_mut().commands();
        DateSelectBuilder::new(2026, 10, 8).spawn(&mut commands)
    };

    app.update();

    // Mutate the date
    if let Some(mut date) = app.world_mut().get_mut::<M3DateSelect>(entity) {
        date.day = 9;
    }

    app.update();

    let events = app.world().resource::<Messages<DateSelected>>();
    let mut reader = events.get_cursor();
    let received = reader.read(events).filter(|e| e.entity == entity).last();
    assert_eq!(
        received.map(|e| (e.year, e.month, e.day)),
        Some((2026, 10, 9))
    );
}
