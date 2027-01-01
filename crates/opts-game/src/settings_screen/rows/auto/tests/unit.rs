//! Unit tests of `opts-game/src/settings_screen/rows/auto.rs`.

use super::*;

fn loc() -> Localization {
    let mut loc = Localization::new("en");
    loc.extend(
        "en",
        include_str!("../../../../settings_registry/messages_en.ftl"),
    );
    loc.extend(
        "de",
        include_str!("../../../../settings_registry/messages_de.ftl"),
    );
    loc
}

#[test]
fn only_an_automatic_zero_is_replaced() {
    let loc = loc();
    let text = |key, cur| shown_value(&loc, None, key, cur);
    assert!(text("gameplay.tile_radius", "0").starts_with("Automatic (currently "));
    assert_eq!(text("gameplay.tile_radius", "3"), "3");
    assert_eq!(text("gameplay.traffic", "0"), "0");
}

#[test]
fn the_message_exists_in_german_too() {
    assert!(loc().has("de", "set-tile-radius-auto"));
}
