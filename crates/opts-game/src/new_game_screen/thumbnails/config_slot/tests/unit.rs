//! Unit tests of `opts-game/src/new_game_screen/thumbnails/config_slot.rs`.

use super::*;

#[test]
fn the_slot_asks_for_the_vehicles_thumbnail_and_carries_a_glyph() {
    let mut world = World::new();
    let slot = {
        let mut commands = world.commands();
        spawn_config_thumb(&mut commands, "citybus", "road")
    };
    world.flush();
    let key = world.get::<RowThumb>(slot).map(|t| t.key.clone());
    assert_eq!(key.as_deref(), Some("veh:citybus"));
    let kids = world.get::<Children>(slot).expect("glyph child");
    assert_eq!(kids.len(), 1);
    assert!(world.get::<HeroGlyph>(kids[0]).is_some());
}
