//! Unit tests of `opts-bevy/src/reporting/state.rs`.

use super::*;

#[test]
fn modal_active_condition_follows_the_resource() {
    let mut world = World::new();
    world.insert_resource(ModalActive(false));
    let mut sys = IntoSystem::into_system(not_modal_active);
    sys.initialize(&mut world);
    assert!(sys.run((), &mut world).unwrap());
    world.insert_resource(ModalActive(true));
    assert!(!sys.run((), &mut world).unwrap());
}
