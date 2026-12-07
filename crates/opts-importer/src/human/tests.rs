//! Field-by-field parity of the profile copies with the parser's values (S14).

use super::*;

const HUM: &str = "[model]\nm.cfg\n[seatheight]\n0.81\n[humangeom]\n0.04\n1.77\n[links]\n0.09\n0.00\n0.92\n0.09\n-0.03\n0.53\n0.02\n1.17\n0.18\n-0.05\n1.43\n0.44\n-0.04\n1.41\n-0.02\n1.55\n0.69\n-0.03\n1.43\n0.90\n-0.03\n1.43\n[walk_param]\n1.4\n70\n0.7\n1.0\n0.0\n[voice]\nM1\n[mass]\n0.07\n[age]\n34\n";

#[test]
fn a_profile_copies_every_field_of_the_parser() {
    let p = parser::HumanProfile::from_text(HUM).unwrap();
    let r = human_profile_from_text(HUM).unwrap();
    assert_eq!(r.model, p.model);
    assert_eq!(
        (r.seat_height_m, r.feet_dist_m, r.height_m),
        (p.seat_height_m, p.feet_dist_m, p.height_m)
    );
    assert_eq!(r.links.hip, p.links.hip.to_array());
    assert_eq!(r.links.knee, p.links.knee.to_array());
    assert_eq!(r.links.waist, p.links.waist.to_array());
    assert_eq!(r.links.shoulder, p.links.shoulder.to_array());
    assert_eq!(r.links.elbow, p.links.elbow.to_array());
    assert_eq!(r.links.neck, p.links.neck.to_array());
    assert_eq!(r.links.hand, p.links.hand.to_array());
    assert_eq!(r.links.finger, p.links.finger.to_array());
    assert_eq!(
        (r.walk.stride_m, r.walk.upper_arm_beta_deg, r.walk.arm_swing),
        (p.walk.stride_m, p.walk.upper_arm_beta_deg, p.walk.arm_swing)
    );
    assert_eq!(
        (r.walk.hip_sway, r.walk.waist_sway),
        (p.walk.hip_sway, p.walk.waist_sway)
    );
    assert_eq!(r.voice, p.voice);
    assert_eq!(r.mass_tonnes, p.mass_tonnes);
    assert_eq!(r.age_years, p.age_years);
    assert_eq!(r.age_years, Some(34));
}

#[test]
fn bytes_and_text_give_the_same_record() {
    assert_eq!(
        human_profile_from_bytes(HUM.as_bytes()).unwrap(),
        human_profile_from_text(HUM).unwrap()
    );
}

#[test]
fn the_eye_constant_is_the_parser_constant() {
    assert_eq!(
        opts_model::EYE_BELOW_CROWN_M,
        parser::EYE_BELOW_CROWN_M,
        "the record's eye offset must equal the parser's"
    );
}

#[test]
fn a_missing_keyword_is_an_error() {
    assert!(human_profile_from_text("[model]\na.cfg\n").is_err());
}
