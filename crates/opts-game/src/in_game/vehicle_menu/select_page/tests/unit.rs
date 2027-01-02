//! Layout of the Select Vehicle modal: a long vehicle name stays inside its row, and the row
//! stays inside the page, at the window sizes and text scales the players use. Headless, with
//! Bevy's real layout and invented names only.

use bevy::ecs::system::RunSystemOnce;
use bevy::ui::{ComputedNode, UiGlobalTransform, UiScale};
use bevy::window::{PrimaryWindow, WindowResolution};
use opts_gui::testing::layout_app;
use opts_gui::theme::{MaterialTheme, UiScalePercent};

use super::super::{ListScroll, MenuRoot};
use super::*;

/// The model of the long vehicle; with its manufacturer the full name is `LONG_NAME`.
const LONG_MODEL: &str = "Demonstration Articulated Testcar Model Extended Edition Mark Seventeen";
/// An invented full name, long enough to be wider than any list column at 1280 px.
const LONG_NAME: &str =
    "Fixture Works Demonstration Articulated Testcar Model Extended Edition Mark Seventeen";

/// An invented name without a space: it cannot wrap at a word boundary.
const UNBROKEN_NAME: &str =
    "FixtureWorksDemonstrationArticulatedTestcarModelExtendedEditionMarkSeventeen";

/// Invented vehicles: a long name, an unbroken long name, and two short ones.
fn catalogue() -> GameCatalogue {
    GameCatalogue {
        maps: Vec::new(),
        vehicles: vec![
            VehicleItem::named("fixture_long", "Fixture Works", LONG_MODEL),
            VehicleItem::named("fixture_a", "Fixture", "Bus A"),
            VehicleItem::named("fixture_b", "Fixture", "Bus B"),
            VehicleItem::named("fixture_unbroken", "", UNBROKEN_NAME),
        ],
    }
}

/// Sets the window to `w` x `h` physical pixels at `scale` (no window system runs headless).
fn resize(app: &mut App, w: u32, h: u32, scale: f32) {
    let mut windows = app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution = WindowResolution::new(w, h);
    }
    let mut cameras = app.world_mut().query::<&mut Camera>();
    for mut camera in cameras.iter_mut(app.world_mut()) {
        camera.computed.target_info = Some(bevy::camera::RenderTargetInfo {
            physical_size: UVec2::new(w, h),
            scale_factor: 1.0,
        });
    }
    app.insert_resource(UiScale(scale));
}

/// The Select Vehicle page at `w` x `h` with the UI scale `percent`, after its layout ran.
fn laid_out(w: u32, h: u32, percent: u32) -> App {
    let mut app = layout_app();
    app.insert_resource(MaterialTheme::dark());
    resize(&mut app, w, h, UiScalePercent::clamped(percent).factor());
    let menu = VehicleMenu {
        vehicle: Some(0),
        ..Default::default()
    };
    let cat = catalogue();
    let theme = MaterialTheme::dark();
    app.world_mut()
        .run_system_once(move |mut commands: Commands| {
            build_select(&mut commands, &theme, &menu, &cat, (0, true));
        })
        .expect("the page builds");
    for _ in 0..4 {
        app.update();
    }
    app
}

/// The rectangle of `e` in physical pixels: its centre from the UI transform, its size from the layout.
fn rect(app: &App, e: Entity) -> Rect {
    let size = app.world().get::<ComputedNode>(e).expect("laid out").size();
    let centre = app
        .world()
        .get::<UiGlobalTransform>(e)
        .expect("placed")
        .translation;
    Rect::from_center_size(centre, size)
}

/// Whether `inner` lies inside `outer`, with half a pixel of rounding.
fn inside(inner: Rect, outer: Rect) -> bool {
    let eps = 0.5;
    inner.min.x >= outer.min.x - eps
        && inner.min.y >= outer.min.y - eps
        && inner.max.x <= outer.max.x + eps
        && inner.max.y <= outer.max.y + eps
}

/// The vehicle list (its scroll list with `ListScroll(0)`).
fn vehicle_list(app: &mut App) -> Entity {
    app.world_mut()
        .query::<(Entity, &ListScroll)>()
        .iter(app.world())
        .find(|(_, s)| s.0 == 0)
        .map(|(e, _)| e)
        .expect("the vehicle list")
}

/// The text of the long name inside a row of `list`: the row is the label's parent, a child of
/// the list. (The detail column shows the same name as a heading; that one is not a list row.)
fn list_text(app: &mut App, list: Entity, text: &str) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &Text)>();
    let found: Vec<Entity> = q
        .iter(app.world())
        .filter(|(_, t)| t.0 == text)
        .map(|(e, _)| e)
        .collect();
    found
        .into_iter()
        .find(|&e| {
            let world = app.world();
            world
                .get::<ChildOf>(e)
                .and_then(|c| world.get::<ChildOf>(c.parent()))
                .is_some_and(|c| c.parent() == list)
        })
        .expect("the long name is a row of the vehicle list")
}

/// The long name's text, its row (the button), the vehicle list, and the whole page are checked:
/// text inside row, row inside list, list inside page, page inside the window.
fn assert_long_name_fits(name: &str, w: u32, h: u32, percent: u32) {
    let mut app = laid_out(w, h, percent);
    let list = vehicle_list(&mut app);
    let text = list_text(&mut app, list, name);
    // The label is the only child of its row (the button).
    let row = app.world().get::<ChildOf>(text).expect("a row").parent();
    let page = app
        .world_mut()
        .query_filtered::<Entity, With<MenuRoot>>()
        .single(app.world())
        .expect("one page");
    let window = Rect::new(0.0, 0.0, w as f32, h as f32);
    let (text_r, row_r, list_r, page_r) = (
        rect(&app, text),
        rect(&app, row),
        rect(&app, list),
        rect(&app, page),
    );
    assert!(
        inside(text_r, row_r),
        "{w}x{h} at {percent}%: text {text_r:?} leaves its row {row_r:?}"
    );
    assert!(
        inside(row_r, list_r),
        "{w}x{h} at {percent}%: row {row_r:?} leaves the list {list_r:?}"
    );
    assert!(
        inside(list_r, page_r),
        "{w}x{h} at {percent}%: list {list_r:?} leaves the page {page_r:?}"
    );
    assert!(
        inside(page_r, window),
        "{w}x{h} at {percent}%: page {page_r:?} leaves the window {window:?}"
    );
}

/// The sizes the players use: 1280x720 and 1920x1080, and the larger text setting at 1920x1080
/// (at 150 % the 900 px minimum of the modal is wider than a 1280 px window, which is not about
/// the name).
const SIZES: [(u32, u32, u32); 3] = [(1280, 720, 100), (1920, 1080, 100), (1920, 1080, 150)];

#[test]
fn a_long_name_with_spaces_fits_its_row_at_every_size() {
    for (w, h, percent) in SIZES {
        assert_long_name_fits(LONG_NAME, w, h, percent);
    }
}

#[test]
fn an_unbroken_long_name_fits_its_row_at_every_size() {
    for (w, h, percent) in SIZES {
        assert_long_name_fits(UNBROKEN_NAME, w, h, percent);
    }
}
