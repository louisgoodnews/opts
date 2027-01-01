//! Unit tests of `opts-benchmark/src/scenery/protocol.rs`.

use super::*;

#[test]
fn messages_round_trip_and_noise_is_ignored() {
    let m = WorkerMsg::Start { key: "abc".into() };
    assert_eq!(WorkerMsg::from_line(&m.to_line()), Some(m));
    assert_eq!(WorkerMsg::from_line("vulkan: some driver chatter"), None);
}
