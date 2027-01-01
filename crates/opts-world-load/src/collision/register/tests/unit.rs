//! Unit tests of `opts-world-load/src/collision/register.rs`.

use super::*;

fn bx(x: f32) -> Obb {
    Obb::new(Vec2::new(x, 0.0), Vec2::new(0.5, 0.5), 0.0, 0.0, 0.1)
}

/// A `[surface]` plate goes to the ground index, not the obstacle index: a bus stopped by a
/// street plate 0.25 m over the ground on Köln Frankenstraße (invisible walls).
#[test]
fn a_surface_object_routes_its_boxes_to_the_ground_plates() {
    let boxes = vec![bx(1.0), bx(2.0)];
    assert_eq!(route(true, boxes.clone()), Route::Plates(boxes));
}

/// Any other object's boxes are walls.
#[test]
fn any_other_object_routes_its_boxes_to_the_obstacles() {
    let boxes = vec![bx(1.0)];
    assert_eq!(route(false, boxes.clone()), Route::Obstacles(boxes));
}
