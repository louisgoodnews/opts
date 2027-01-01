//! Unit tests of `opts-world-load/src/collision/player/event.rs`.

use super::*;

#[test]
fn coll_energy_uses_half_m_v_squared_and_clamps_negatives() {
    assert!((coll_energy(10_000.0, 2.0) - 20_000.0).abs() < 1e-3);
    assert_eq!(coll_energy(-5.0, 3.0), 0.0);
    assert_eq!(coll_energy(10_000.0, -3.0), 0.0);
}

#[test]
fn collision_event_ignores_separating_velocity() {
    let closing = CollisionEvent::from_velocity(
        Entity::PLACEHOLDER,
        0,
        Vec2::X,
        0.1,
        10_000.0,
        Vec2::new(-2.0, 5.0),
    );
    assert!((closing.energy - 20_000.0).abs() < 1e-3);

    let separating = CollisionEvent::from_velocity(
        Entity::PLACEHOLDER,
        0,
        Vec2::X,
        0.1,
        10_000.0,
        Vec2::new(2.0, 0.0),
    );
    assert_eq!(separating.energy, 0.0);
}
