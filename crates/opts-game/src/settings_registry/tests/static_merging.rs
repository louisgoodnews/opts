//! `graphics.static_merging` (OPTS-183): off by default and kept in the settings file.

use super::*;

const KEY: &str = "graphics.static_merging";

#[test]
fn static_merging_is_off_by_default_and_round_trips_through_the_file() {
    let r = registry();
    let mut s = GameSettings::default();
    assert_eq!(
        r.value(&s, KEY),
        Some(SettingValue::Bool(false)),
        "static merging must be registered and off by default"
    );
    r.set(&mut s, &caps(), KEY, "true").expect("valid");
    let mut conn = Connection::open_in_memory().expect("db");
    crate::settings::save_to_connection(&s, &mut conn).expect("save");
    let mut loaded = GameSettings::default();
    crate::settings::apply_from_connection(&mut loaded, &conn).expect("load");
    assert_eq!(r.value(&loaded, KEY), Some(SettingValue::Bool(true)));
}
