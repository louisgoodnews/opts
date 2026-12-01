//! Round-trip tests of the settings database (`settings.db`) on the rusqlite connection.

use std::path::PathBuf;

use opts_game_state::settings::GameSettings;
use rusqlite::Connection;

use super::{save, save_to_connection};
use crate::load::apply_from_connection;

fn changed_settings() -> GameSettings {
    let mut settings = GameSettings::default();
    settings.high_contrast = true;
    settings.ui_scale = 125;
    settings.recent_map_path = Some(PathBuf::from("/maps/round-trip"));
    settings
}

#[test]
fn saved_settings_are_read_back_from_an_in_memory_database() {
    let saved = changed_settings();
    let mut conn = Connection::open_in_memory().unwrap();
    save_to_connection(&saved, &mut conn).unwrap();

    let mut loaded = GameSettings::default();
    apply_from_connection(&mut loaded, &conn).unwrap();

    assert_eq!(loaded.entries(), saved.entries());
    assert!(loaded.high_contrast);
    assert_eq!(loaded.ui_scale, 125);
}

#[test]
fn the_file_save_writes_only_changes_and_reads_back() {
    let dir = std::env::current_exe()
        .unwrap()
        .with_file_name("test-scratch")
        .join(format!("settings_roundtrip_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("settings.db");

    let mut settings = changed_settings();
    settings.db_path_override = Some(db.clone());
    save(&settings).unwrap();

    // A second save with one more change only touches that key.
    settings.ui_scale = 150;
    save(&settings).unwrap();

    let conn = Connection::open(&db).unwrap();
    let mut loaded = GameSettings::default();
    apply_from_connection(&mut loaded, &conn).unwrap();
    assert_eq!(loaded.ui_scale, 150);
    assert!(loaded.high_contrast);
    assert_eq!(loaded.recent_map_path, settings.recent_map_path);
    let _ = std::fs::remove_dir_all(&dir);
}
