//! Unit tests of `opts-game/src/passengers/draw.rs`.

use super::*;

#[test]
fn a_seated_passenger_rests_on_the_seat_with_the_feet_on_the_floor() {
    // The trailer of the MAN NG 272 (GN92): floor at 0.632 m, a seat contact point at
    // 1.071 m (h = 0.439 m above the floor); a character with its hip joint 0.84 m above
    // its feet, its knee 0.43 m, its `[seatheight]` 0.75 m (the aXYZ figures).
    let profile = opts_importer::human::human_profile_from_text(
        "[model]\nm.cfg\n[seatheight]\n0.75\n[humangeom]\n0.2\n1.75\n[links]\n0.10\n-0.01\n0.84\n0.14\n-0.02\n0.43\n-0.01\n1.05\n0.17\n-0.05\n1.39\n0.43\n-0.08\n1.34\n-0.05\n1.49\n0.69\n-0.08\n1.34\n0.89\n-0.08\n1.34\n[walk_param]\n1.4\n70\n0.7\n1.0\n0.0\n[voice]\nM2\n[mass]\n0.07\n",
    )
    .unwrap();
    let (floor, h) = (0.632_f32, 1.071_f32 - 0.632);
    let contact = omsi_to_bevy_pos(Vec3::new(-0.893, 2.556, 1.071));
    let hip = hip_offset(&profile);
    let lift = seat_hip_lift(&profile);
    assert!(
        (lift - 0.09).abs() < 1e-5,
        "the hip joint is above the cushion"
    );
    let pivots = opts_bevy::rest_pivots(&profile);
    let q = opts_bevy::seated_rotations(&profile, h);
    // The right sole in the root frame: hip, thigh, shin.
    let sole_local =
        pivots[4] + q[4] * ((pivots[6] - pivots[4]) + q[6] * Vec3::new(0.0, -pivots[6].y, 0.0));
    for rot in [0.0_f32, 90.0, 180.0] {
        let r = Quat::from_rotation_y(-rot.to_radians());
        let root = seated_root(contact, r, hip, lift);
        let hips = root + r * hip;
        assert!(
            (hips - (contact + Vec3::Y * lift)).length() < 1e-5,
            "the hips are on the seat"
        );
        let sole = root + r * sole_local;
        assert!(
            (sole.y - floor).abs() < 0.01,
            "rot {rot}: the feet rest on the floor ({} vs {floor})",
            sole.y
        );
    }
}
