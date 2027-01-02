//! Script textures (`[scripttexture]`): the canvas moved to the `opts-script-canvas` crate (S13
//! step C). This module keeps the old `formats::vehicles::script_texture` paths; the golden test
//! of the parser-fed output stays here, because it reads the parser's `.oft` format.

pub use opts_script_canvas::{CpuScriptTexture, GlyphCell, GlyphCells, ScriptTextureCanvas};

#[cfg(test)]
#[path = "script_texture/tests/unit.rs"]
mod tests;
