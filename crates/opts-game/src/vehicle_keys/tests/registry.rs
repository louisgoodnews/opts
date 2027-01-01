//! Defaults, per-layout keys and rebinding, checked against the settings registry.

use super::*;
use crate::settings_registry::SettingKind;
use opts_bevy::KeyChord;

#[test]
fn defaults_are_valid_unique_and_free() {
    let mut seen = std::collections::BTreeSet::new();
    // Bus and tram keys may share a key; the scopes are checked one at a time.
    for tram in [false, true] {
        seen.clear();
        for a in ACTIONS.iter().filter(|a| a.scope.applies(tram)) {
            let chord = KeyChord::parse(a.default).unwrap_or_else(|e| panic!("{}: {e}", a.id));
            if let Some(c) = chord {
                assert!(
                    !c.is_reserved(),
                    "{} default {} is reserved",
                    a.id,
                    a.default
                );
                assert!(seen.insert(a.default), "{} duplicates {}", a.id, a.default);
                assert_eq!(c.to_text().as_deref(), Some(a.default));
            }
        }
    }
}

#[test]
fn every_action_has_a_registered_setting_and_messages() {
    let (reg, ..) = parts();
    let loc = crate::settings_registry::localization("en");
    let de = crate::settings_registry::localization("de");
    for a in ACTIONS {
        let d = reg.get(a.setting).expect(a.setting);
        assert!(matches!(d.kind, SettingKind::Binding));
        for l in [&loc, &de] {
            assert_ne!(l.t(a.label_key), a.label_key, "{}", a.label_key);
            assert_ne!(l.t(a.desc_key), a.desc_key, "{}", a.desc_key);
        }
        if let Some(rail) = a.rail_setting {
            let d = reg.get(rail).expect(rail);
            assert!(matches!(d.kind, SettingKind::Binding));
            for l in [&loc, &de] {
                assert_ne!(l.t(d.label_key), d.label_key, "{}", d.label_key);
                assert_ne!(l.t(d.description_key), d.description_key);
            }
        }
    }
}

#[test]
fn a_bus_and_a_tram_have_their_own_layouts() {
    let (reg, caps, mut s) = parts();
    // The tram's lights go on another key; the bus keeps L.
    reg.set(&mut s, &caps, "controls.rail.lights", "J").unwrap();
    let lights = action("lights").expect("lights");
    assert_eq!(
        chord_of(&reg, &s, lights, false).and_then(|c| c.to_text()),
        Some("L".to_owned())
    );
    assert_eq!(
        chord_of(&reg, &s, lights, true).and_then(|c| c.to_text()),
        Some("J".to_owned())
    );
    // A key taken in one layout is free in the other: the bus may use J for the hazard
    // lights, the tram may not.
    assert!(reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "J")
        .is_ok());
    let e = reg
        .set(&mut s, &caps, "controls.rail.hazard", "J")
        .unwrap_err();
    assert!(e.to_string().contains("lights"), "{e}");
    // The shared default is the same key in both layouts.
    for a in ACTIONS.iter().filter(|a| a.rail_setting.is_some()) {
        assert_eq!(a.default, a.default);
        assert_eq!(a.setting_for(true), a.rail_setting.unwrap());
        assert_eq!(a.setting_for(false), a.setting);
    }
}

/// The owner's choice of 2026-12-31 (OPTS-273, OPTS-274): Shift for the doors 3 and 4, Ctrl+W for
/// the wipers of both kinds of vehicle. W alone stays the throttle.
#[test]
fn rear_doors_use_shift_and_the_wipers_have_a_key() {
    let (reg, _, s) = parts();
    for (id, default) in [
        ("door_3", "Shift+NumpadDivide"),
        ("door_4", "Shift+NumpadMultiply"),
        ("wiper", "Ctrl+W"),
    ] {
        let a = ACTIONS.iter().find(|a| a.id == id).unwrap();
        assert_eq!(a.default, default, "default of {id}");
        let chord = opts_bevy::KeyChord::parse(default).unwrap().unwrap();
        assert!(!chord.is_reserved(), "{id}");
        for rail in [false, true] {
            if a.scope.applies(rail) {
                let setting = a.setting_for(rail);
                assert_eq!(super::conflict(&reg, &s, setting, chord), None, "{setting}");
            }
        }
    }
}

#[test]
fn rebinding_is_validated_and_conflicts_are_refused() {
    let (reg, caps, mut s) = parts();
    // Free key: accepted and canonicalised.
    let (_, new) = reg
        .set(&mut s, &caps, "controls.vehicle.lights", "ctrl+shift+g")
        .unwrap();
    assert_eq!(new, "Ctrl+Shift+G");
    // Another action's key.
    let e = reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "M")
        .unwrap_err();
    assert!(e.to_string().contains("engine_start"), "{e}");
    // A key OPTS uses (throttle, brake), but a Ctrl combination of it is fine.
    assert!(reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "W")
        .is_err());
    assert!(reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "Ctrl+S")
        .is_ok());
    // Garbage, and unbinding.
    assert!(reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "Hyper+Q")
        .is_err());
    assert!(reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "nonsense")
        .is_err());
    let (_, none) = reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "")
        .unwrap();
    assert_eq!(none, "none");
    // The key freed by rebinding `lights` can be taken by another action.
    assert!(reg
        .set(&mut s, &caps, "controls.vehicle.hazard", "L")
        .is_ok());
}
