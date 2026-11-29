//! Typed reading of the `.ocu` reader on synthetic fixtures built in code (ADR-0002).

mod common;

use common::{crlf, fixture};
use opts_omsi_ocu::{parse, Date, EXTENSION};

#[test]
fn extension_constant_is_ocu() {
    assert_eq!(EXTENSION, "ocu");
}

#[test]
fn valid_minimal_file_parses_to_typed_fields() {
    let file = parse(&fixture()).expect("synthetic fixture is valid");
    let valid = file.valid.expect("valid range");
    assert_eq!(
        valid.first,
        Date {
            year: 2000,
            month: 1,
            day: 1
        }
    );
    assert_eq!(valid.last.year, 2099);
    assert_eq!(file.line.as_deref(), Some("LINE-A"));
    assert_eq!(file.number_tours.len(), 2);
    assert_eq!(file.number_tours[0].fleet, 3010);
    assert_eq!(file.number_tours[1].tour, "Tour two");
    assert_eq!(file.type_tours[0].kind, "KIND-X");
    let pref = file.types_preferred.expect("types_prefered block");
    assert!((pref.factor - 0.9).abs() < f64::EPSILON);
    assert_eq!(pref.vehicles.len(), 2);
    assert_eq!(file.only_types.as_deref().map(<[String]>::len), Some(1));
}

#[test]
fn every_block_is_kept_in_file_order_including_end_markers() {
    let file = parse(&fixture()).unwrap();
    let keys: Vec<&str> = file.blocks.iter().map(|b| b.keyword.as_str()).collect();
    assert_eq!(
        keys,
        [
            "valid",
            "line",
            "number_tour",
            "end",
            "type_tour",
            "end",
            "types_prefered",
            "end",
            "onlytypes",
            "end"
        ]
    );
    assert_eq!(file.block("VALID").unwrap().line, 1, "lookup ignores case");
}

#[test]
fn file_without_final_line_break_parses() {
    let mut bytes = fixture();
    bytes.truncate(bytes.len() - 2);
    assert!(parse(&bytes).is_ok());
}

#[test]
fn unknown_keyword_is_kept_as_a_block_not_an_error() {
    let mut bytes = fixture();
    bytes.extend_from_slice(b"[novel]\r\nsome value\r\n");
    let file = parse(&bytes).expect("unknown keywords are not an error");
    assert_eq!(file.block("novel").unwrap().values, ["some value"]);
}

#[test]
fn a_repeated_keyword_keeps_its_first_block_in_the_typed_field() {
    let bytes = crlf(&["[line]", "FIRST", "[line]", "SECOND"]);
    let file = parse(&bytes).unwrap();
    assert_eq!(file.line.as_deref(), Some("FIRST"));
    assert_eq!(file.blocks.len(), 2);
}

#[test]
fn every_prefix_of_the_fixture_parses_or_fails_without_panicking() {
    let bytes = fixture();
    for end in 0..=bytes.len() {
        let _ = parse(&bytes[..end]);
    }
}
