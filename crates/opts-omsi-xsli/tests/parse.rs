//! Tests of the `.xsli` reader on synthetic fixtures built in code (ADR-0002: no install content).

mod common;

use common::fixture;
use opts_omsi_xsli::{parse, EXTENSION};

#[test]
fn extension_constant_is_xsli() {
    assert_eq!(EXTENSION, "xsli");
}

#[test]
fn valid_minimal_file_parses_to_typed_project() {
    let project = parse(fixture().as_bytes()).expect("synthetic fixture is valid");
    assert_eq!(project.index_id, 3);
    assert_eq!(project.file_name.as_deref(), Some("demo.sli"));
    assert_eq!(project.author.as_deref(), Some("Synthetic Author"));
    assert_eq!(project.default_length, 2);
    assert_eq!(project.half_cant_width, 0);
    assert!(!project.unsaved_changes);

    assert_eq!(project.height_profiles.len(), 1);
    let profile = &project.height_profiles[0];
    assert_eq!(profile.index_id, 1);
    assert_eq!(profile.name, "Demo & test");
    assert_eq!(profile.start_point, -0.2);
    assert_eq!(profile.end_height, 0.4);

    assert_eq!(project.textures.len(), 1);
    let texture = &project.textures[0];
    assert_eq!(texture.filename, "demo.bmp");
    assert!(texture.puddles);
    assert!(!texture.moisture);

    assert_eq!(project.texture_wraps.len(), 1);
    let wrap = &project.texture_wraps[0];
    assert_eq!(wrap.texture_end_pt, 2.25);
    assert!(wrap.texture.as_ref().is_some_and(|t| t.moisture));
}

#[test]
fn history_snapshot_is_a_nested_project_without_file_name() {
    let project = parse(fixture().as_bytes()).expect("synthetic fixture is valid");
    let history = project.history.as_deref().expect("fixture has a History");
    assert_eq!(history.index_id, 2);
    assert_eq!(history.file_name, None);
    assert!(history.unsaved_changes);
    assert!(history.height_profiles.is_empty());
}

#[test]
fn every_truncation_returns_an_error_and_does_not_panic() {
    let text = fixture();
    let trimmed = text.trim_end();
    for end in 0..trimmed.len() {
        let prefix = &text.as_bytes()[..end];
        assert!(parse(prefix).is_err(), "prefix of {end} bytes parsed");
    }
}
