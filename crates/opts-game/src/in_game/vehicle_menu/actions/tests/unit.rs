//! Tests of the button actions: an idle pass must leave the menu unchanged (OPTS-154). A pass that
//! takes a mutable borrow of the menu every frame counts as a change, and the menu rebuilds
//! every frame, which drops the hover and click state of its buttons.

use super::*;
use crate::in_game::formation_menu::FormationCommands;
use crate::in_game::vehicle_menu::plugin::MenuCommands;
use crate::session_vehicles::SessionVehicles;

/// What `record_changed` saw of the menu, one flag per frame.
#[derive(Resource, Default)]
struct Seen(Vec<bool>);

fn record_changed(menu: Res<VehicleMenu>, mut seen: ResMut<Seen>) {
    seen.0.push(menu.is_changed());
}

#[test]
fn an_idle_action_pass_does_not_mark_the_menu_changed() {
    // `menu_actions` runs every frame; with no click and no remote command it must not take a
    // mutable borrow of the menu, or every frame counts as a change and rebuilds the menu (OPTS-154).
    let mut app = App::new();
    app.insert_resource(SessionVehicles::default())
        .insert_resource(MenuCommands::default())
        .insert_resource(FormationCommands::default())
        .insert_resource(VehicleMenu {
            page: Page::Main,
            ..Default::default()
        })
        .insert_resource(Seen::default())
        .add_message::<ButtonClicked>()
        .add_systems(Update, (menu_actions, record_changed).chain());
    for _ in 0..4 {
        app.update();
    }
    let seen = &app.world().resource::<Seen>().0;
    // The first frame counts the insertion; from the second frame on the menu must be idle.
    assert_eq!(
        &seen[1..],
        &[false, false, false],
        "an idle action pass marked the menu changed: {seen:?}"
    );
}
