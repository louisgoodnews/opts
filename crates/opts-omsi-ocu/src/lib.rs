//! # OPTS OMSI `.ocu` files (`opts-omsi-ocu`)
//!
//! Reader for the car-use rules (`maps/<Map>/car_use/`, 9 files in the 2026-11-29 installation).
//! The format is a keyword-block text file: `[keyword]` on its own line, values on the following
//! lines, CRLF line ends, ASCII only in every installed file. The block scan and the text decoding
//! come from `opts-omsi-scan`, as in `opts-omsi-oop`.
//!
//! What the reader establishes from the structure only:
//!
//! - `[valid]`: two `yyyymmdd` dates (first and last day of validity).
//! - `[line]`: one line name.
//! - `[number_tour]` and `[type_tour]`: tab-separated rows, closed by `[end]`. In `[number_tour]`
//!   the first field is a numeric fleet number; in `[type_tour]` it is text.
//! - `[types_prefered]`: a decimal preference factor, then vehicle files, closed by `[end]`.
//! - `[onlytypes]`: vehicle files, closed by `[end]`.
//!
//! What the keywords *mean* (the role of `[type_tour]`'s first field, the exact effect of the
//! preference factor) is not decided here; the spec page `docs/src/formats/text/misc-types.md`
//! marks that ❓.
//!
//! Synthetic fixtures only (ADR-0002): the tests build their input in code.

#![warn(missing_docs)]
#![deny(unsafe_code)]

mod error;
mod fields;
mod model;
mod scan;

pub use error::OcuError;
pub use model::{Date, NumberTour, OcuBlock, OcuFile, TypeTour, TypesPreferred, ValidRange};

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "ocu";

/// Parses the bytes of one `.ocu` file.
///
/// Encoding is detected as in `opts-omsi-scan` (UTF-8 with a BOM stripped, else CP1252), but a
/// UTF-16 mark or a NUL byte is an [`OcuError::Encoding`]. Indented lines are comments and are not
/// values. Blank lines are skipped. A line cut off inside a keyword is an error, and so is a list
/// without its `[end]`.
///
/// # Errors
/// See [`OcuError`].
pub fn parse(bytes: &[u8]) -> Result<OcuFile, OcuError> {
    let blocks = scan::scan(bytes)?;
    let mut file = OcuFile::default();
    for block in &blocks {
        match block.keyword.as_str() {
            "valid" if file.valid.is_none() => file.valid = Some(fields::valid_range(block)?),
            "line" if file.line.is_none() => file.line = Some(fields::single_value(block)?),
            "number_tour" if file.number_tours.is_empty() => {
                file.number_tours = fields::number_tours(block)?;
            }
            "type_tour" if file.type_tours.is_empty() => {
                file.type_tours = fields::type_tours(block)?;
            }
            "types_prefered" if file.types_preferred.is_none() => {
                file.types_preferred = Some(fields::types_preferred(block)?);
            }
            "onlytypes" if file.only_types.is_none() => {
                file.only_types = Some(block.values.clone());
            }
            _ => {}
        }
    }
    file.blocks = blocks;
    Ok(file)
}
