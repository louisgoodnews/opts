//! The start distance of the external view of the player's vehicle. The view starts far enough
//! back to see the whole consist: the head and every unit coupled behind it, so the distance
//! follows the consist's length rather than a fixed number. A solo bus gets the distance it has
//! always had.

/// External-view distance per metre of consist (the factor that gave a solo bus its distance).
pub const CHASE_PER_LENGTH_M: f32 = 1.3;

/// Chase distance (m) of a consist: its head's length (m) plus the length of every unit behind
/// it (`trailers_length_m`, zero for a solo vehicle), times [`CHASE_PER_LENGTH_M`].
#[must_use]
pub fn consist_chase_distance(head_length_m: f32, trailers_length_m: f32) -> f32 {
    (head_length_m + trailers_length_m.max(0.0)) * CHASE_PER_LENGTH_M
}
