//! Text on script textures (`STTextOut`): the glyph cells of the OMSI bitmap fonts drawn onto a
//! canvas in the colour the script set with `STSetColor` (alpha included), with the font's alpha
//! bitmap as coverage of each pixel. The matrix script of the MAN New Lion's City draws its
//! text in red with alpha 0 and reads the red channel back pixel by pixel to light its LEDs, so
//! the colour channels must carry the colour whatever the alpha is.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use opts_importer::install::find_file;
use opts_types::path::{escapes, reject_escape};

use crate::host_callbacks::ScriptTextureCanvas;
use crate::install::OmsiInstall;
use crate::text_texture::{decode_bitmaps, load_font_files, FontBitmaps, OftFont};

/// The bitmaps of the fonts of a game session, decoded the first time a font is drawn with.
/// Indexed like the font list the scripts get from `GetFontIndex`.
#[derive(Clone, Default)]
pub struct FontBitmapSource {
    files: Arc<Vec<Option<(PathBuf, PathBuf)>>>,
    cache: Arc<Mutex<HashMap<usize, Option<Arc<FontBitmaps>>>>>,
}

impl FontBitmapSource {
    /// Finds the bitmap files of every font of the installation (nothing is decoded yet).
    #[must_use]
    pub fn new(install: &OmsiInstall) -> Self {
        let files = load_font_files(install)
            .into_iter()
            .map(|(dir, font)| {
                Some((
                    install.find_in(&dir, &font.bitmap)?,
                    install.find_in(&dir, &font.alpha)?,
                ))
            })
            .collect();
        Self {
            files: Arc::new(files),
            cache: Arc::default(),
        }
    }

    /// The bitmaps of font number `index`; `None` when its files are missing or unreadable.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<Arc<FontBitmaps>> {
        let mut cache = self.cache.lock().ok()?;
        cache
            .entry(index)
            .or_insert_with(|| {
                let (colour, alpha) = self.files.get(index)?.as_ref()?;
                match decode_bitmaps(colour, alpha) {
                    Ok(b) => Some(Arc::new(b)),
                    Err(e) => {
                        tracing::error!(at = %crate::position_tag::position_tag(), font = index, "script texture font unusable: {e}");
                        None
                    }
                }
            })
            .clone()
    }
}

/// The file `rel` below `base` the way OMSI's Windows paths name it: backslashes separate, `..`
/// goes up and every name matches whatever its letter case on this file system.
///
/// `base` lies below the install `root`, and a `..` that climbs above `root` is rejected (`None`,
/// logged by `opts_types::path::reject_escape`), never clamped: a file outside the install is never
/// resolved. This is the rule `OmsiInstall::find_in` applies, composed here from `opts-types`'s
/// `escapes` and `reject_escape` and the importer's `find_file` against the root.
#[must_use]
pub fn resolve_path(root: &std::path::Path, base: &std::path::Path, rel: &str) -> Option<PathBuf> {
    let prefix = base.strip_prefix(root).ok()?;
    let joined = format!("{}/{}", prefix.to_string_lossy(), rel);
    if escapes(&joined) {
        reject_escape(rel, base);
        return None;
    }
    find_file(root, &joined)
}

/// Draws `text` with its top left corner at (`x`, `y`): every pixel of a glyph cell moves each
/// channel of the canvas towards the canvas's current colour by the glyph's coverage; each glyph
/// moves the pen on by its width (cell including its gap) plus `spacing`.
pub fn draw_text(
    canvas: &mut dyn ScriptTextureCanvas,
    x: i32,
    y: i32,
    font: &OftFont,
    bitmaps: &FontBitmaps,
    text: &str,
    spacing: i32,
) {
    // The glyphs are opaque whatever alpha `STSetColor` set: the ATRON AFR4 sets alpha 0 (red
    // 255) and shows its canvas as a `[matl_transmap]`, whose alpha is the text; the matrix
    // displays read the red channel (`VMatrix.osc`); `STDrawRect` keeps the set alpha (the LED
    // dots of the matrices).
    let [_, cr, cg, cb] = canvas.current_color();
    let colour = [cr, cg, cb, 255];
    let (cw, ch) = (canvas.width() as i32, canvas.height() as i32);
    let line = font.line_height.max(1) as i32;
    let mut pen = x;
    let buffer = canvas.raw_rgba_mut();
    for c in text.chars() {
        let Some(glyph) = font.chars.get(&c) else {
            pen += (line / 2).max(4) + spacing;
            continue;
        };
        let width = glyph.x_end.saturating_sub(glyph.x_start) as i32;
        for gy in 0..line {
            let py = y + gy;
            if py < 0 || py >= ch {
                continue;
            }
            let sy = glyph.y_top + gy as u32;
            for gx in 0..width {
                let px = pen + gx;
                if px < 0 || px >= cw {
                    continue;
                }
                let sx = glyph.x_start + gx as u32;
                if !bitmaps.contains(sx, sy) {
                    continue;
                }
                let cover = u32::from(bitmaps.coverage(sx, sy));
                if cover == 0 {
                    continue;
                }
                let o = ((py * cw + px) * 4) as usize;
                let dst = &mut buffer[o..o + 4];
                // Each channel moves towards the colour (alpha towards opaque) by the coverage.
                let inv = 255 - cover;
                for (d, c) in dst.iter_mut().zip(colour) {
                    *d = ((u32::from(c) * cover + u32::from(*d) * inv) / 255) as u8;
                }
            }
        }
        pen += width + spacing;
    }
    canvas.mark_dirty();
}

#[cfg(test)]
#[path = "script_text/tests/unit.rs"]
mod tests;
