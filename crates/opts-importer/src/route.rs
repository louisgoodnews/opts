//! Depot (`.hof`) files, copied field by field from the parser's `HofFile` into the records of
//! `opts-model` (S12, R3: the parser's values are copied, never re-derived). The timetable
//! records are in [`timetable`]; the parity tests are in `route/tests/unit.rs`.

use opts_model::{HofBusStop, HofFile, HofRoute, HofTerminus};
use opts_omsi::formats::hof as parser;

use crate::ScanError;

pub mod timetable;
pub mod timetable_tree;

#[cfg(test)]
#[path = "route/tests/unit.rs"]
mod tests;
#[cfg(test)]
mod tree_tests;

pub use timetable::*;
pub use timetable_tree::*;

/// Parses a `.hof` with the parser and copies the result.
///
/// # Errors
/// The bytes hold no recognized depot section (the parser's message).
pub fn hof_from_bytes(bytes: &[u8]) -> Result<HofFile, ScanError> {
    parser::HofFile::parse_bytes(bytes)
        .map(|h| hof_from_parsed(&h))
        .map_err(|e| ScanError(e.to_string()))
}

/// The record of a parsed depot file, copied field by field. The parser's lookup indexes are not
/// copied: they are rebuilt from the lists by the consumer.
#[must_use]
pub fn hof_from_parsed(h: &parser::HofFile) -> HofFile {
    HofFile {
        name: h.name.clone(),
        service_trip: h.service_trip.clone(),
        global_strings: h.global_strings.clone(),
        suite_directories: h.suite_directories.clone(),
        stringcount_terminus: h.stringcount_terminus,
        stringcount_busstop: h.stringcount_busstop,
        termini: h.termini.iter().map(terminus_from_parsed).collect(),
        busstops: h.busstops.iter().map(hof_busstop_from_parsed).collect(),
        routes: h.routes.iter().map(route_from_parsed).collect(),
    }
}

/// One terminus row, copied field by field.
#[must_use]
pub fn terminus_from_parsed(t: &parser::HofTerminus) -> HofTerminus {
    HofTerminus {
        code: t.code,
        ident: t.ident.clone(),
        strings: t.strings.clone(),
        all_exit: t.all_exit,
    }
}

/// One bus stop row of a depot file, copied field by field.
#[must_use]
pub fn hof_busstop_from_parsed(b: &parser::HofBusStop) -> HofBusStop {
    HofBusStop {
        ident: b.ident.clone(),
        strings: b.strings.clone(),
    }
}

/// One route of a depot file, copied field by field.
#[must_use]
pub fn route_from_parsed(r: &parser::HofRoute) -> HofRoute {
    HofRoute {
        route_code: r.route_code,
        route_string: r.route_string.clone(),
        terminus_code: r.terminus_code,
        line_string: r.line_string.clone(),
        busstops: r.busstops.clone(),
    }
}
