//! Draw distance of scenery objects (M-0029): objects whose bounding sphere lies entirely
//! beyond the limit are hidden, and shown again once they are back within it.

use bevy::prelude::*;

use super::SceneryLod;

/// Extent assumed for an object without a measured bounding sphere (m).
pub const DEFAULT_EXTENT_M: f32 = 50.0;
/// Distance by which an object must come back inside the limit before it is shown again (m).
pub const HYSTERESIS_M: f32 = 20.0;
/// Seconds between two culling passes.
const INTERVAL_S: f32 = 0.25;

/// How far scenery objects are drawn from the main camera.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct SceneryDrawDistance {
    /// Limit in metres; `None` draws every object that is resident.
    pub metres: Option<f32>,
}

/// Marks the root of a placed scenery object as subject to the draw distance (every placed
/// object, not only those with a runtime hierarchy).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct SceneryDrawRoot;

/// Marks an object root hidden by the draw distance (and only those: the system never touches
/// the visibility of an object it did not hide itself).
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct DistanceCulled;

/// Whether an object at `distance` with bounding `extent` is culled by `limit`; `was_culled`
/// applies the hysteresis so objects at the border do not flicker.
#[must_use]
pub fn is_culled(distance: f32, extent: f32, limit: f32, was_culled: bool) -> bool {
    let inside = distance - extent;
    if was_culled {
        inside > limit - HYSTERESIS_M
    } else {
        inside > limit
    }
}

type SceneryDrawObject<'a> = (
    Entity,
    &'a GlobalTransform,
    Option<&'a SceneryLod>,
    Has<DistanceCulled>,
    &'a mut Visibility,
);

/// Hides scenery object roots beyond [`SceneryDrawDistance`] and restores them.
pub fn scenery_draw_distance_system(
    time: Res<Time>,
    limit: Res<SceneryDrawDistance>,
    mut since: Local<f32>,
    cameras: Query<(&Camera, &GlobalTransform), With<crate::MainCamera>>,
    mut objects: Query<SceneryDrawObject<'_>, With<SceneryDrawRoot>>,
    mut commands: Commands,
) {
    *since += time.delta_secs();
    if *since < INTERVAL_S && !limit.is_changed() {
        return;
    }
    *since = 0.0;
    let camera = cameras
        .iter()
        .find(|(c, _)| c.is_active)
        .map(|(_, t)| t.translation());
    for (entity, transform, lod, culled, mut visibility) in &mut objects {
        let want = match (limit.metres, camera) {
            (Some(m), Some(cam)) => {
                let extent = lod.map_or(DEFAULT_EXTENT_M, |l| l.radius);
                is_culled(transform.translation().distance(cam), extent, m, culled)
            }
            (Some(_), None) => culled,
            (None, _) => false,
        };
        if want == culled {
            continue;
        }
        if want {
            *visibility = Visibility::Hidden;
            commands.entity(entity).insert(DistanceCulled);
        } else {
            *visibility = Visibility::Inherited;
            commands.entity(entity).remove::<DistanceCulled>();
        }
    }
}

#[cfg(test)]
#[path = "draw_distance/tests/unit.rs"]
mod tests;
