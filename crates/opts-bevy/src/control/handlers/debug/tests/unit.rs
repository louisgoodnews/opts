//! Unit tests of `opts-bevy/src/control/handlers/debug.rs`.

use super::*;

#[test]
fn dump_and_check_answer_with_default_diagnostics() {
    let mut world = World::new();
    let Outcome::Done(Ok(dump)) = debug_dump(&mut world, &Value::Null) else {
        panic!("expected Ok dump");
    };
    assert_eq!(
        dump["snapshots"]["build"]["protocol_version"],
        PROTOCOL_VERSION
    );

    let Outcome::Done(Ok(check)) = debug_check(&mut world, &Value::Null) else {
        panic!("expected Ok check");
    };
    assert_eq!(check["ok"], true);
    assert!(check["checks"].is_array());
}
