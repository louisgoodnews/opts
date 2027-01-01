//! Unit tests of `opts-bevy/src/vehicle_triggers/door_lock.rs`.

use super::*;

#[test]
fn the_door_triggers_of_the_vehicles_are_recognised_and_the_others_are_not() {
    for yes in [
        "door0",
        "door1_drag",
        "door3_off",
        "bus_doorfront0",
        "bus_doormiddle1",
        "bus_doorrear0",
        "cp_bus_door_all",
        "door_all",
    ] {
        assert!(operates_passenger_door(yes), "{yes}");
    }
    for no in [
        "bus_doorfront0_lock",
        "door_haltewunsch_1",
        "door_haltewunsch_2",
        "door_haltewunsch_2_off",
        "door_kinderwagenwunsch",
        "cp_schalter_kinderwagen",
        "bus_dooraft",
        "door_aussenoeffner",
        "cp_Fahrertuer",
        "door_halt_inw",
        "kw_s_N",
        "ev_doortriggeropen_0",
        "automatic_D",
    ] {
        assert!(!operates_passenger_door(no), "{no}");
    }
}

#[test]
fn only_a_moving_vehicle_holds_them_back() {
    assert!(held_back("door0", 20.0));
    assert!(held_back("bus_doorfront0", -5.0));
    assert!(!held_back("door0", 1.0));
    assert!(!held_back("door_haltewunsch_1", 50.0));
    assert!(
        !held_back("door_haltewunsch_2", 50.0),
        "the rear button is a request, not a door"
    );
    assert!(
        !held_back("cp_schalter_kinderwagen", 50.0),
        "the baby switch is not a door"
    );
}
