//! Tests of the audited OMSI-to-PBR mapping.

use super::*;
use crate::material::{specular_power_to_roughness, specular_to_reflectance};

#[test]
fn a_black_specular_colour_is_matte_whatever_the_power() {
    assert_eq!(audited_roughness(100.0, 0.0), 1.0);
    assert_eq!(audited_roughness(10_000.0, 0.0), 1.0);
}

#[test]
fn a_white_specular_colour_keeps_the_legacy_roughness() {
    let white = specular_luma([1.0, 1.0, 1.0]);
    assert!((white - 1.0).abs() < 1e-4);
    for power in [0.0, 16.0, 50.0, 200.0] {
        let r = audited_roughness(power, white);
        assert!(
            (r - specular_power_to_roughness(power)).abs() < 1e-6,
            "power {power}: {r}"
        );
    }
}

#[test]
fn roughness_falls_monotonically_as_specular_rises() {
    let mut last = 1.0_f32;
    for step in 0..=10 {
        let luma = FULL_SPECULAR_LUMA * step as f32 / 10.0;
        let r = audited_roughness(100.0, luma);
        assert!(r <= last, "roughness rose at luma {luma}: {last} -> {r}");
        last = r;
    }
}

#[test]
fn audited_roughness_stays_in_the_unit_interval() {
    for power in [0.0, 1.0, 50.0, 1e6] {
        for luma in [0.0, 0.1, 0.5, 1.0] {
            let r = audited_roughness(power, luma);
            assert!((0.0..=1.0).contains(&r), "power {power} luma {luma} -> {r}");
        }
    }
}

#[test]
fn reflectance_is_zero_for_black_and_capped_at_bevy_half() {
    assert_eq!(audited_reflectance(0.0), 0.0);
    assert_eq!(audited_reflectance(0.5), 0.5);
    assert_eq!(audited_reflectance(3.0), 0.5);
}

#[test]
fn white_specular_gives_the_same_reflectance_as_the_legacy_mapping() {
    let white = [1.0, 1.0, 1.0];
    let luma = specular_luma(white);
    assert!((audited_reflectance(luma) - specular_to_reflectance(white)).abs() < 1e-4);
}

#[test]
fn smoothstep_is_clamped_and_hits_both_ends() {
    assert_eq!(smoothstep(0.0, 1.0, -5.0), 0.0);
    assert_eq!(smoothstep(0.0, 1.0, 5.0), 1.0);
    assert!((smoothstep(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
}

#[test]
fn the_default_model_is_the_legacy_mapping() {
    assert_eq!(MaterialModel::default(), MaterialModel::Legacy);
}

#[test]
fn the_legacy_model_reproduces_the_previous_mapping_exactly() {
    for power in [0.0, 5.0, 50.0, 500.0] {
        for specular in [[0.0; 3], [0.2; 3], [1.0; 3], [0.5, 0.3, 0.1]] {
            assert_eq!(
                map_roughness_reflectance(MaterialModel::Legacy, power, specular),
                (
                    specular_power_to_roughness(power),
                    specular_to_reflectance(specular)
                ),
            );
        }
    }
}

#[test]
fn the_audited_model_makes_a_black_specular_matte_while_legacy_keeps_it_glossy() {
    let (audited_r, audited_f) = map_roughness_reflectance(MaterialModel::Audited, 500.0, [0.0; 3]);
    assert_eq!((audited_r, audited_f), (1.0, 0.0));
    let (legacy_r, _) = map_roughness_reflectance(MaterialModel::Legacy, 500.0, [0.0; 3]);
    assert!(legacy_r < 0.5);
}

#[test]
fn the_settings_words_round_trip_and_unknown_words_are_rejected() {
    for model in [MaterialModel::Legacy, MaterialModel::Audited] {
        assert_eq!(MaterialModel::parse(model.as_str()), Some(model));
    }
    assert_eq!(
        MaterialModel::parse(" audited "),
        Some(MaterialModel::Audited)
    );
    assert_eq!(MaterialModel::parse("glossy"), None);
}
