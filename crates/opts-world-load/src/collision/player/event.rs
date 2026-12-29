//! Contact event and collision energy calculation for M-0171 / ISS-044 (decision 0078).

use opts_bevy::bevy::prelude::*;

/// Contact event produced when the player's vehicle hits an obstacle or AI vehicle.
///
/// `energy` is `0.5 * mass_kg * v_n^2` (joules), where `v_n` is the removed closing speed
/// along `normal`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollisionEvent {
    /// Player vehicle entity that collided.
    pub entity: Entity,
    /// Part of the chain that hit (`0` = head, `k` = `k`-th trailer).
    pub part: usize,
    /// Contact push normal (unit vector pointing out of the obstacle).
    pub normal: Vec2,
    /// Overlap depth (m).
    pub depth: f32,
    /// Collision energy in joules (`0.5 * m * v_n^2`).
    pub energy: f32,
}

impl opts_bevy::bevy::ecs::message::Message for CollisionEvent {}

impl CollisionEvent {
    /// Builds a [`CollisionEvent`] from the vehicle mass (kg) and velocity (m/s).
    #[must_use]
    pub fn from_velocity(
        entity: Entity,
        part: usize,
        normal: Vec2,
        depth: f32,
        mass_kg: f32,
        velocity: Vec2,
    ) -> Self {
        let closing_speed = (-velocity.dot(normal.normalize_or_zero())).max(0.0);
        Self {
            entity,
            part,
            normal,
            depth,
            energy: coll_energy(mass_kg, closing_speed),
        }
    }
}

/// Computes collision energy in joules: `0.5 * mass_kg * v_n^2`.
///
/// Negative mass or speed inputs are clamped to `0.0`.
#[must_use]
pub fn coll_energy(mass_kg: f32, normal_speed_m_s: f32) -> f32 {
    let m = mass_kg.max(0.0);
    let v = normal_speed_m_s.max(0.0);
    0.5 * m * v * v
}

#[cfg(test)]
mod tests {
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
}
