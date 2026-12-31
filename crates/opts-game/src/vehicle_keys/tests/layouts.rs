//! Which keys a bus layout and a tram layout refuse, checked through the settings the player
//! changes (`SettingsRegistry::set`, the path of the settings page and of `settings.set`).

use super::*;

/// A setting of the bus layout and one of the tram layout (both the same action, `hazard`).
const BUS: &str = "controls.vehicle.hazard";
const TRAM: &str = "controls.rail.hazard";

/// The refusal of `key` on `setting` in a fresh set of settings, `None` when it is accepted.
fn refusal(setting: &str, key: &str) -> Option<String> {
    let (reg, caps, mut s) = parts();
    reg.set(&mut s, &caps, setting, key)
        .err()
        .map(|e| e.to_string())
}

#[test]
fn w_and_s_are_refused_in_both_layouts() {
    // W is the bus's throttle and the tram's direction selector; S the brake and the reverse
    // switch. Both kinds read them, so neither layout may bind them.
    for (setting, key, holder) in [
        (BUS, "W", "throttle"),
        (TRAM, "W", "rail_forward"),
        (BUS, "S", "brake"),
        (TRAM, "S", "rail_reverse"),
    ] {
        let e = refusal(setting, key).unwrap_or_else(|| panic!("{setting} accepts {key}"));
        assert!(e.contains(holder), "{setting} {key}: {e}");
    }
}

#[test]
fn the_gears_are_free_in_a_tram_layout_and_still_refused_in_a_bus_layout() {
    // A tram has no gear selector: D, N and R do nothing there, so a tram may bind them. A bus
    // reads them as its gears.
    for key in ["D", "N", "R"] {
        assert_eq!(refusal(TRAM, key), None, "tram layout refuses {key}");
        let e = refusal(BUS, key).unwrap_or_else(|| panic!("bus layout accepts {key}"));
        assert!(e.contains("gear_"), "bus {key}: {e}");
    }
}

#[test]
fn f3_is_free_in_a_bus_layout_and_refused_in_a_tram_layout() {
    // F3 hands the controls to the other cab of a tram; a bus has no second cab.
    assert_eq!(refusal(BUS, "F3"), None);
    let e = refusal(TRAM, "F3").expect("tram layout accepts F3");
    assert!(e.contains("rail_switch_cab"), "{e}");
}

#[test]
fn keys_that_both_kinds_read_stay_refused_in_both_layouts() {
    // The second pedal, which the viewpoint editor also reads as its row key (ArrowDown), and
    // Escape (menus) are read in a cab of either kind. Plain Tab (the mirrors) and plain Space are
    // not pinned here: `moved_by_an_action` matches the key alone, so the Shift+Tab and
    // Shift+Space actions let a bus take Tab and both layouts take Space (a known gap).
    for key in ["ArrowDown", "Escape"] {
        assert!(refusal(BUS, key).is_some(), "bus layout accepts {key}");
        assert!(refusal(TRAM, key).is_some(), "tram layout accepts {key}");
    }
}

#[test]
fn a_ctrl_combination_of_a_gear_is_free_in_both_layouts() {
    // Ctrl+ combinations of reserved keys are not reserved (`KeyChord::is_reserved`).
    assert_eq!(refusal(BUS, "Ctrl+D"), None);
    assert_eq!(refusal(TRAM, "Ctrl+D"), None);
}

#[test]
fn a_freed_key_still_clashes_within_the_tram_layout() {
    // A freed key keeps the tram layout's own clash check: D bound to one tram action is refused
    // for another tram action.
    let (reg, caps, mut s) = parts();
    reg.set(&mut s, &caps, TRAM, "D")
        .expect("tram layout takes D");
    let e = reg
        .set(&mut s, &caps, "controls.rail.lights", "D")
        .expect_err("two tram actions share D");
    assert!(e.to_string().contains("hazard"), "{e}");
}
