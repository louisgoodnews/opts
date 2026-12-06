//! Tests of the model record: each field equals the value `BusManifest::parse` gives.

use super::*;

const CAMS: &str = "[friendlyname]\nMAN\nSD202\nBVG\n\n[model]\nmodel.cfg\n\n\
[add_camera_driver]\n0.3\n1.0\n1.2\n-0.1\n60\n0\n-5\n\
[view_schedule]\n\
[add_camera_driver]\n-0.3\n1.1\n1.2\n-0.1\n60\n10\n-5\n\
[add_camera_pax]\n0.5\n-2.0\n1.0\n0.4\n70\n180\n-8\n\
[view_ticketselling]\n\
[add_camera_reflexion]\n-1.2\n2.0\n1.5\n0\n50\n180\n-10\n\
[add_camera_reflexion_2]\n1.2\n2.1\n1.5\n0\n45\n0\n-12\n3.5\n\
[set_camera_std]\n1\n\
[set_camera_outside_center]\n0.0\n-3.0\n1.8\n\
[set_camera_outside_center]\n0.1\n-4.0\n2.0\n";

fn both(text: &str) -> (BusManifest, BusModelRecord) {
    let m = BusManifest::parse(text).unwrap();
    let r = bus_model_from_manifest(&m);
    (m, r)
}

#[test]
fn the_friendly_name_and_model_cfg_equal_the_parser_values() {
    let (m, r) = both(CAMS);
    assert_eq!(
        r.friendly_name,
        Some(BusIdentity {
            manufacturer: "MAN".into(),
            model: "SD202".into(),
            livery: "BVG".into(),
        })
    );
    assert_eq!(r.model_cfg.as_deref(), Some("model.cfg"));
    assert_eq!(r.model_cfg, m.model_cfg);
    assert_eq!(r.mass_tonnes, m.mass_tonnes);
}

#[test]
fn every_driver_and_pax_camera_field_equals_the_parser_value() {
    let (m, r) = both(CAMS);
    assert_eq!(r.cameras.driver.len(), m.driver_cameras.len());
    assert_eq!(r.cameras.driver.len(), 2);
    for (got, want) in r.cameras.driver.iter().zip(&m.driver_cameras) {
        assert_eq!(
            (got.x, got.y, got.z, got.dist),
            (want.x, want.y, want.z, want.dist)
        );
        assert_eq!(
            (got.fov_deg, got.yaw_deg, got.pitch_deg),
            (want.fov_deg, want.yaw_deg, want.pitch_deg)
        );
        assert_eq!(got.is_driver, want.is_driver);
        assert_eq!(got.is_schedule_view, want.is_schedule_view);
        assert_eq!(got.is_ticket_view, want.is_ticket_view);
    }
    assert_eq!(r.cameras.pax.len(), m.pax_cameras.len());
    assert_eq!(r.cameras.pax.len(), 1);
    assert_eq!(
        r.cameras.pax[0].is_ticket_view,
        m.pax_cameras[0].is_ticket_view
    );
    assert_eq!(r.cameras.pax[0].yaw_deg, m.pax_cameras[0].yaw_deg);
}

#[test]
fn every_mirror_camera_field_equals_the_parser_value() {
    let (m, r) = both(CAMS);
    assert_eq!(r.cameras.mirror.len(), m.mirror_cameras.len());
    assert_eq!(r.cameras.mirror.len(), 2);
    for (got, want) in r.cameras.mirror.iter().zip(&m.mirror_cameras) {
        assert_eq!((got.x, got.y, got.z), (want.x, want.y, want.z));
        assert_eq!(got.param4, want.param4);
        assert_eq!(got.fov_deg, want.fov_deg);
        assert_eq!(got.yaw_deg, want.yaw_deg);
        assert_eq!(got.pitch_deg, want.pitch_deg);
        assert_eq!(got.param8, want.param8);
    }
    assert_eq!(r.cameras.mirror[0].param8, None);
    assert_eq!(r.cameras.mirror[1].param8, Some(3.5));
}

#[test]
fn the_default_index_and_pivot_are_the_parser_values_last_block_wins() {
    let (m, r) = both(CAMS);
    assert_eq!(r.cameras.std_camera_index, m.std_camera_index);
    assert_eq!(r.cameras.std_camera_index, Some(1));
    assert_eq!(
        r.cameras.outside_camera_center,
        m.outside_camera_center.map(|v| v.to_array())
    );
    assert_eq!(r.cameras.outside_camera_center, Some([0.1, -4.0, 2.0]));
}

#[test]
fn a_manifest_without_cameras_or_name_has_empty_values() {
    let r = bus_model_from_bytes(b"[mass]\n9.0\n").unwrap();
    let want = BusModelRecord {
        mass_tonnes: Some(9.0),
        ..BusModelRecord::default()
    };
    assert_eq!(r, want);
}

#[test]
fn bytes_and_manifest_give_the_same_record() {
    let (_, from_manifest) = both(CAMS);
    let from_bytes = bus_model_from_bytes(CAMS.as_bytes()).unwrap();
    assert_eq!(from_bytes, from_manifest);
}
