//! Unit tests of `opts-game/src/menu/background.rs`.

use super::*;
use opts_gui::theme::contrast::{composite_over, contrast_ratio};

/// A flat grey image's stats, as `decode_map_picture` would measure them.
fn grey_stats(v: u8) -> ImageLuminance {
    let px: Vec<u8> = (0..400).flat_map(|_| [v, v, v, 255]).collect();
    luminance_stats(&px, 4)
}

#[test]
fn title_text_keeps_contrast_over_a_bright_and_a_dark_picture_in_every_theme() {
    for theme in [
        MaterialTheme::dark(),
        MaterialTheme::light(),
        MaterialTheme::high_contrast(),
    ] {
        for v in [255, 0, 128] {
            let scrim = menu_scrim_color(&theme, grey_stats(v));
            let backdrop = Color::srgb_u8(v, v, v);
            let over = composite_over(scrim, backdrop);
            for role in TEXT_ON_PICTURE {
                let ratio = contrast_ratio(theme.scheme.get(role), over);
                assert!(
                    ratio >= 4.5,
                    "{:?} picture {v} {role:?}: {ratio:.2}",
                    theme.kind()
                );
            }
        }
    }
}

#[test]
fn the_scrim_follows_a_theme_change() {
    let mut app = App::new();
    app.insert_resource(MaterialTheme::dark())
        .add_systems(Update, sync_menu_scrim);
    let e = app
        .world_mut()
        .spawn((
            MenuBackgroundScrim(grey_stats(255)),
            BackgroundColor(Color::NONE),
        ))
        .id();
    app.update();
    let dark = app.world().get::<BackgroundColor>(e).map(|b| b.0);
    *app.world_mut().resource_mut::<MaterialTheme>() = MaterialTheme::light();
    app.update();
    let light = app.world().get::<BackgroundColor>(e).map(|b| b.0);
    assert_ne!(dark, light);
    assert_ne!(dark, Some(Color::NONE));
}
