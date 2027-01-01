//! Unit tests of `opts-game/src/home/hero.rs`.

use super::*;

fn aspect(r: Rect) -> f32 {
    r.width() / r.height()
}

#[test]
fn a_wide_node_crops_the_top_and_bottom_of_a_squarer_picture() {
    let r = cover_rect(Vec2::new(1600.0, 1200.0), Vec2::new(1000.0, 250.0));
    assert!((aspect(r) - 4.0).abs() < 1e-3);
    assert_eq!((r.min.x, r.max.x), (0.0, 1600.0));
    assert!((r.min.y - (1200.0 - 400.0) / 2.0).abs() < 1e-3);
}

#[test]
fn a_tall_node_crops_the_sides_and_always_stays_inside_the_picture() {
    let image = Vec2::new(1600.0, 900.0);
    for node in [
        Vec2::new(300.0, 600.0),
        Vec2::new(1600.0, 900.0),
        Vec2::new(10.0, 10.0),
    ] {
        let r = cover_rect(image, node);
        assert!(
            r.min.x >= 0.0
                && r.min.y >= 0.0
                && r.max.x <= image.x + 1e-3
                && r.max.y <= image.y + 1e-3
        );
        assert!((aspect(r) - node.x / node.y).abs() < 1e-3, "{node:?}");
    }
}

#[test]
fn a_degenerate_node_shows_the_whole_picture() {
    let r = cover_rect(Vec2::new(100.0, 50.0), Vec2::ZERO);
    assert_eq!(r.size(), Vec2::new(100.0, 50.0));
}
