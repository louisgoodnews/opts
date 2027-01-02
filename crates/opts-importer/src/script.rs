//! Script set inputs: the text of a `.osc` script and the variable lists and constant files of a
//! vehicle or scenery script set, read with `opts-omsi` into plain values for `opts-sim`.

use opts_omsi::formats::constfile::ConstFile;
use opts_omsi::formats::text::decode_bytes;
use opts_omsi::formats::varlist::VarList;

#[cfg(test)]
#[path = "script/tests/unit.rs"]
mod tests;

/// A constant file as the simulation applies it: scalars and curves in file order, plus the
/// parser's warnings.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ConstFileData {
    /// `[const]` scalars in file order (duplicates are kept; later entries win when applied).
    pub scalars: Vec<(String, f32)>,
    /// `[newcurve]` curves in file order: the name and the `(x, y)` points, sorted by `x`.
    pub curves: Vec<(String, Vec<(f32, f32)>)>,
    /// Human-readable warnings from the parser (skipped entries, unsorted curves).
    pub warnings: Vec<String>,
}

/// Decodes the bytes of a script file (UTF-16 with a byte order mark, or the legacy text
/// encoding) into text, the same way the parser decodes every OMSI text file.
#[must_use]
pub fn script_text(bytes: &[u8]) -> String {
    decode_bytes(bytes)
}

/// The variable names of a `[varnamelist]` or `[stringvarnamelist]` file, in file order.
#[must_use]
pub fn varlist_names(bytes: &[u8]) -> Vec<String> {
    VarList::parse(bytes).names
}

/// Parses a constant file into the plain [`ConstFileData`].
#[must_use]
pub fn constfile_data(bytes: &[u8]) -> ConstFileData {
    let file = ConstFile::parse(bytes);
    ConstFileData {
        scalars: file.scalars,
        curves: file
            .curves
            .into_iter()
            .map(|c| (c.name, c.points))
            .collect(),
        warnings: file.warnings,
    }
}
