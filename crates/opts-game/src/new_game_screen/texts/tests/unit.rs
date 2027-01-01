//! Unit tests of `opts-game/src/new_game_screen/texts.rs`.

use super::*;
use crate::new_game_screen::types::VehicleItem;

#[test]
fn texts_name_things_the_way_the_user_knows_them() {
    let loc = Localization::new("en");
    let mut cat = GameCatalogue::default();
    let mut v = VehicleItem::named("MAN_SD77", "MAN", "SD77");
    v.default_livery = "Beige".into();
    cat.vehicles.push(v);
    let s = NewGameSetup {
        selected_map: "Berlin".into(),
        selected_entry_point: "Rathaus".into(),
        selected_vehicle: "MAN SD77".into(),
        year: 1989,
        month: 10,
        day: 9,
        ..NewGameSetup::default()
    };
    assert_eq!(where_text(&s), "Berlin · Rathaus");
    assert_eq!(what_text(&loc, &cat, &s), "MAN SD77 · Beige");
    assert_eq!(date_text(&loc, &s), "9 October 1989");
    assert_eq!(
        when_text(&loc, &WeatherCatalogue::default(), &s),
        "9 October 1989 08:30 · Clear day"
    );
    let de = Localization::new("de");
    assert_eq!(date_text(&de, &s), "9. Oktober 1989");
}
