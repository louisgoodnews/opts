//! M-0100: the script texture (`ST*`) calls and the font calls, run through the script engine
//! (`ScriptEngine::from_sources` + `set_external_handler` with the vehicle host callbacks), not
//! through the handler alone. Each script reads its results back into variables.

use std::sync::{Arc, RwLock};

use opts_bevy::host_callbacks::{vehicle_callbacks_with_context, VehicleHostContext};
use opts_core::formats::script_texture::{CpuScriptTexture, ScriptTextureCanvas};
use opts_sim::script::ScriptEngine;

/// An engine with one 64 x 32 canvas (texture 0) and the vehicle callbacks, after `init`.
fn engine(script: &str) -> (ScriptEngine, Arc<RwLock<Vec<CpuScriptTexture>>>) {
    let textures = Arc::new(RwLock::new(vec![CpuScriptTexture::new(64, 32)]));
    let ctx = VehicleHostContext {
        script_textures: textures.clone(),
        ..Default::default()
    };
    let (mut e, diags) = ScriptEngine::from_sources(&[("t.osc", script)]);
    assert!(diags.is_empty(), "compile: {diags:?}\n{script}");
    e.set_external_handler(vehicle_callbacks_with_context(ctx));
    e.run_init();
    let run = e.drain_diagnostics();
    assert!(run.is_empty(), "run: {run:?}");
    (e, textures)
}

#[test]
fn lock_colour_rect_pixel_read_and_unlock_reach_the_canvas() {
    let (e, textures) = engine(
        "{init}
0 (M.V.STLock)
0 255 255 128 64 (M.V.STSetColor)
0 2 2 10 10 (M.V.STDrawRect)
0 5 5 (M.V.STReadPixel)
0 (M.V.STGetR) (S.L.r)
0 (M.V.STGetG) (S.L.g)
0 (M.V.STGetB) (S.L.b)
0 (M.V.STGetA) (S.L.a)
0 (M.V.STUnlock)
{end}",
    );
    // STSetColor order is tex, A, R, G, B.
    assert_eq!(e.get("r"), 255.0);
    assert_eq!(e.get("g"), 128.0);
    assert_eq!(e.get("b"), 64.0);
    assert_eq!(e.get("a"), 255.0);
    let t = &textures.read().unwrap()[0];
    assert!(!t.is_locked());
    assert!(t.is_dirty());
}

#[test]
fn draw_pixel_writes_the_colour_at_one_place_and_new_tex_clears_it() {
    let (e, textures) = engine(
        "{init}
0 (M.V.STLock)
0 255 0 255 0 (M.V.STSetColor)
0 7 9 (M.V.STDrawPixel)
0 7 9 (M.V.STReadPixel)
0 (M.V.STGetG) (S.L.g)
0 (M.V.STUnlock)
0 (M.V.STNewTex)
0 0 0 (M.V.STReadPixel)
0 (M.V.STGetG) (S.L.g2)
{end}",
    );
    assert_eq!(e.get("g"), 255.0, "STDrawPixel must draw in the set colour");
    assert_eq!(e.get("g2"), 0.0, "STNewTex clears the canvas");
    assert!(textures.read().unwrap()[0].is_dirty());
}

#[test]
fn filter_leaves_the_drawn_pixels_as_they_are() {
    let (e, _) = engine(
        "{init}
0 (M.V.STLock)
0 255 255 0 0 (M.V.STSetColor)
0 3 3 (M.V.STDrawPixel)
0 (M.V.STUnlock)
0 (M.V.STFilter)
0 3 3 (M.V.STReadPixel)
0 (M.V.STGetR) (S.L.r)
0 (M.V.STGetR) (S.L.r2)
{end}",
    );
    assert_eq!(e.get("r"), 255.0);
    assert_eq!(e.get("r2"), 255.0);
}

#[test]
fn copy_colour_is_a_stub_that_leaves_the_stack_as_declared() {
    // STCopyColor takes one float and returns nothing: a marker below it must survive.
    let (e, _) = engine(
        "{init}
7 0 (M.V.STCopyColor) (S.L.m)
{end}",
    );
    assert_eq!(e.get("m"), 7.0);
}

#[test]
fn text_length_without_fonts_counts_eight_units_per_character() {
    // No font is loaded: GetFontIndex answers 0 and TextLength falls back to 8 units a character.
    let (e, _) = engine(
        "{init}
\"Hof\" (M.V.GetFontIndex) (S.L.f)
\"abc\" 0 (M.V.TextLength) (S.L.w)
{end}",
    );
    assert_eq!(e.get("f"), 0.0);
    assert_eq!(e.get("w"), 24.0);
}
