//! Vehicle view tests: the horizontal to vertical field of view.

use super::*;

#[test]
fn horizontal_to_vertical_fov() {
    let v = fov_y_from_horizontal(90.0, 16.0 / 9.0);
    assert!((v.to_degrees() - 58.7).abs() < 0.2, "{}", v.to_degrees());
    assert!((fov_y_from_horizontal(60.0, 1.0).to_degrees() - 60.0).abs() < 1e-3);
}

#[test]
fn zoom_factor_one_keeps_the_views_own_field_of_view() {
    assert_eq!(zoomed_fov_deg(60.0, 1.0), 60.0);
    assert_eq!(
        zoomed_fov_deg(150.0, 1.0),
        150.0,
        "a view's own field of view is never changed"
    );
}

#[test]
fn zoom_scales_the_field_of_view_within_the_limits() {
    assert!((zoomed_fov_deg(60.0, 0.5) - 30.0).abs() < 1e-4);
    assert!((zoomed_fov_deg(60.0, 1.5) - 90.0).abs() < 1e-4);
    assert_eq!(
        zoomed_fov_deg(100.0, 1.5),
        120.0,
        "zooming out stops at the upper limit"
    );
    assert_eq!(
        zoomed_fov_deg(30.0, 0.5),
        20.0,
        "zooming in stops at the lower limit"
    );
}
