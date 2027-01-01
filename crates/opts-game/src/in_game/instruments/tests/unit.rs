//! Unit tests of `opts-game/src/in_game/instruments.rs`.

use super::*;

#[test]
fn texts_and_panels_follow_the_variant() {
    let mut app = App::new();
    app.insert_resource(MaterialTheme::dark())
        .insert_resource(InstrumentVariant::Day)
        .add_systems(Update, sync_instrument_tokens);
    let t = app
        .world_mut()
        .spawn((InstrumentInk::Text, TextColor(Color::BLACK)))
        .id();
    let p = app
        .world_mut()
        .spawn((
            InstrumentPanel,
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
        ))
        .id();
    app.update();
    let day = app.world().get::<TextColor>(t).map(|c| c.0);
    assert_eq!(day, Some(MaterialTheme::dark().instruments.day.text));
    *app.world_mut().resource_mut::<InstrumentVariant>() = InstrumentVariant::Night;
    app.update();
    let night = app.world().get::<TextColor>(t).map(|c| c.0);
    assert_eq!(night, Some(MaterialTheme::dark().instruments.night.text));
    assert_eq!(
        app.world().get::<BackgroundColor>(p).map(|b| b.0),
        Some(MaterialTheme::dark().instruments.night.panel)
    );
}

#[test]
fn an_alarm_ink_uses_the_alarm_colour() {
    let mut app = App::new();
    app.insert_resource(MaterialTheme::dark())
        .insert_resource(InstrumentVariant::Day)
        .add_systems(Update, sync_instrument_tokens);
    let t = app
        .world_mut()
        .spawn((InstrumentInk::Ok, TextColor(Color::BLACK)))
        .id();
    app.update();
    *app.world_mut().get_mut::<InstrumentInk>(t).expect("ink") = InstrumentInk::Alarm;
    app.update();
    assert_eq!(
        app.world().get::<TextColor>(t).map(|c| c.0),
        Some(MaterialTheme::dark().instruments.day.alarm)
    );
}
