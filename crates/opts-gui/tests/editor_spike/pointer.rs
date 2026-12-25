//! Mouse selection: click, double and triple click, and drag, as triggered picking events. This
//! drives the widget's own observers with the real layout; it does not test hit testing.

use bevy::camera::NormalizedRenderTarget;
use bevy::picking::backend::HitData;
use bevy::picking::events::{Pointer, PointerDrag, PointerPress};
use bevy::picking::pointer::{Location, PointerButton, PointerId};
use bevy::prelude::*;

use crate::buffer::buffer;
use crate::support::{caret, input, spike};

/// Window position inside the third line, just right of the left edge.
const LINE_3: Vec2 = Vec2::new(0.5, 40.0);

fn pointer(position: Vec2) -> Pointer {
    let target = NormalizedRenderTarget::None {
        width: 1280,
        height: 720,
    };
    Pointer::new(PointerId::Mouse, Location { target, position })
}

fn press(app: &mut App, entity: Entity, at: Vec2, count: u8) {
    app.world_mut().trigger(PointerPress {
        entity,
        pointer: pointer(at),
        button: PointerButton::Primary,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        count,
    });
    app.update();
}

#[test]
fn click_places_the_caret_and_more_clicks_select() {
    let (mut app, e) = spike();
    let text = buffer();
    let third: usize = text.lines().take(2).map(|l| l.len() + 1).sum();
    press(&mut app, e, LINE_3, 1);
    assert_eq!(caret(&app, e), third);
    press(&mut app, e, LINE_3, 2);
    assert_eq!(input(&app, e).editor().selected_text(), Some("line"));
    press(&mut app, e, LINE_3, 3);
    assert_eq!(input(&app, e).editor().selected_text(), Some(&*text));
}

#[test]
fn drag_selects_across_lines() {
    let (mut app, e) = spike();
    press(&mut app, e, Vec2::new(0.5, 8.0), 1);
    app.world_mut().trigger(PointerDrag {
        entity: e,
        pointer: pointer(LINE_3),
        button: PointerButton::Primary,
        distance: LINE_3,
        delta: LINE_3,
    });
    app.update();
    let two_lines: String = buffer().split_inclusive('\n').take(2).collect();
    assert_eq!(input(&app, e).editor().selected_text(), Some(&*two_lines));
}
