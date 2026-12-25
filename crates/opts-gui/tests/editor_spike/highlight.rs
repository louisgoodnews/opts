//! Highlighting is not offered by `EditableText` (one style for the whole field). This checks the
//! workaround's premise: a `Text` with coloured spans lays glyphs out where the editor does, so it
//! can be drawn over an editor whose own text is transparent.

use bevy::prelude::*;
use bevy::text::{LineBreak, TextLayout, TextLayoutInfo};

use crate::buffer::buffer;
use crate::support::spike;

fn positions(app: &App, e: Entity) -> Vec<Vec2> {
    let info = app.world().get::<TextLayoutInfo>(e).expect("layout");
    info.glyphs.iter().map(|g| g.position).collect()
}

#[test]
fn coloured_text_overlay_matches_the_editor_glyph_positions() {
    let (mut app, editor) = spike();
    let text = buffer();
    let (head, tail) = text.split_at(4);
    let font = TextFont {
        font_size: 14.0.into(),
        ..default()
    };
    let layout = TextLayout {
        linebreak: LineBreak::NoWrap,
        ..default()
    };
    let overlay = app
        .world_mut()
        .spawn((
            Text::new(head),
            font.clone(),
            layout,
            TextColor(Color::srgb(1.0, 0.0, 0.0)),
        ))
        .with_children(|p| {
            p.spawn((TextSpan::new(tail), font, TextColor(Color::WHITE)));
        })
        .id();
    app.update();
    app.update();
    let (a, b) = (positions(&app, editor), positions(&app, overlay));
    assert!(a.len() > 10_000, "glyphs: {}", a.len());
    assert_eq!(a.len(), b.len());
    let worst = a.iter().zip(&b).map(|(a, b)| a.distance(*b));
    let worst = worst.fold(0.0, f32::max);
    assert!(worst <= 1.0, "worst glyph offset {worst}");
}
