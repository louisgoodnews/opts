//! Unit tests of `opts-bevy/src/head_track/opentrack.rs`.

use super::*;

fn encode(values: [f64; 6]) -> [u8; OPENTRACK_PACKET_LEN] {
    let mut buf = [0_u8; OPENTRACK_PACKET_LEN];
    for (i, v) in values.iter().enumerate() {
        buf[i * 8..i * 8 + 8].copy_from_slice(&v.to_le_bytes());
    }
    buf
}

#[test]
fn decodes_valid_packet_and_rejects_short_or_nan() {
    assert!(decode_opentrack_packet(&[0_u8; 16]).is_none());
    let nan_pkt = encode([f64::NAN, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert!(decode_opentrack_packet(&nan_pkt).is_none());

    let pkt = encode([10.0, -5.0, 20.0, 30.0, -15.0, 5.0]);
    let pose = decode_opentrack_packet(&pkt).expect("valid pose");
    assert!((pose.x - 0.10).abs() < 1e-5);
    assert!((pose.y + 0.05).abs() < 1e-5);
    assert!((pose.z - 0.20).abs() < 1e-5);
    assert!((pose.yaw - 30.0_f32.to_radians()).abs() < 1e-5);
}

#[test]
fn udp_source_drains_queue_and_returns_newest_pose() {
    let mut src = OpentrackUdpSource::bind("127.0.0.1:0".parse().unwrap()).expect("bind");
    let addr = src.local_addr().expect("addr");
    assert_eq!(src.poll().expect("empty"), None);

    let sender = UdpSocket::bind("127.0.0.1:0").expect("sender");
    sender
        .send_to(&encode([0.0, 0.0, 0.0, 10.0, 0.0, 0.0]), addr)
        .expect("send 1");
    sender
        .send_to(&encode([0.0, 0.0, 0.0, 25.0, 0.0, 0.0]), addr)
        .expect("send 2");
    let pose = src.poll().expect("poll").expect("pose");
    assert!((pose.yaw - 25.0_f32.to_radians()).abs() < 1e-5);
}
