//! Unit tests of `opts-bevy/src/capture/ivf.rs`.

use super::*;

#[test]
fn header_and_frames_round_trip() {
    let path = crate::capture::test_scratch().join(format!("opts_ivf_{}.ivf", std::process::id()));
    let mut w = IvfWriter::create(&path, b"AV01", 320, 180, 30).expect("create");
    w.write_frame(0, &[1, 2, 3]).expect("frame");
    w.write_frame(1, &[4; 10]).expect("frame");
    let size = w.finish().expect("finish");
    let bytes = std::fs::read(&path).expect("read");
    assert_eq!(bytes.len() as u64, size);
    let info = inspect(&bytes).expect("inspect");
    assert_eq!(
        info,
        IvfInfo {
            fourcc: *b"AV01",
            width: 320,
            height: 180,
            header_frames: 2,
            counted_frames: 2,
            last_pts: 1
        }
    );
    assert!(
        inspect(&bytes[..bytes.len() - 1]).is_err(),
        "truncation is detected"
    );
}
