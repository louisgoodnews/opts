//! Unit tests of `opts-gui/src/theme/scale.rs`.

use super::*;

#[test]
fn percent_is_clamped_and_converted() {
    assert_eq!(UiScalePercent::clamped(10).0, 75);
    assert_eq!(UiScalePercent::clamped(500).0, 200);
    assert_eq!(UiScalePercent(150).factor(), 1.5);
    assert_eq!(UiScalePercent(100).increased().0, 125);
    assert_eq!(UiScalePercent(75).decreased().0, 75);
    assert_eq!(UiScalePercent(200).increased().0, 200);
}

#[test]
fn small_text_is_raised_to_the_floor_and_larger_text_is_untouched() {
    let mut app = App::new();
    app.insert_resource(MinTextSize::default())
        .add_systems(Update, clamp_text_size);
    let small = app.world_mut().spawn(TextFont::from_font_size(10.0)).id();
    let big = app.world_mut().spawn(TextFont::from_font_size(20.0)).id();
    app.update();
    let px = |app: &App, e| match app.world().get::<TextFont>(e).map(|f| f.font_size) {
        Some(FontSize::Px(p)) => p,
        _ => -1.0,
    };
    assert_eq!(px(&app, small), 12.0);
    assert_eq!(px(&app, big), 20.0);
}

fn layout_class_of(width: f32, scale: f32) -> LayoutClass {
    let mut app = App::new();
    let mut window = Window::default();
    window.resolution.set(width, 700.0);
    app.insert_resource(UiScale(scale))
        .init_resource::<LayoutClass>()
        .add_systems(Update, update_layout_class);
    app.world_mut().spawn((window, PrimaryWindow));
    app.update();
    *app.world().resource::<LayoutClass>()
}

#[test]
fn the_layout_class_follows_the_window_width_in_layout_pixels() {
    assert_eq!(layout_class_of(800.0, 1.0), LayoutClass::Compact);
    assert_eq!(layout_class_of(1024.0, 1.0), LayoutClass::Medium);
    assert_eq!(layout_class_of(1920.0, 1.0), LayoutClass::Expanded);
    // 1920 physical-ish pixels at 200 % scale leave 960 layout pixels: medium
    assert_eq!(layout_class_of(1920.0, 2.0), LayoutClass::Medium);
    // 1024 at 125 % leave 819 layout pixels: compact
    assert_eq!(layout_class_of(1024.0, 1.25), LayoutClass::Compact);
}

#[test]
fn ui_scale_follows_the_setting() {
    let mut app = App::new();
    app.insert_resource(UiScale::default())
        .insert_resource(UiScalePercent(150))
        .add_systems(Update, apply_ui_scale);
    app.update();
    assert_eq!(app.world().resource::<UiScale>().0, 1.5);
}
