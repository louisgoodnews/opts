//! Tests of the `.dat` star-table reader on synthetic fixtures built in code (ADR-0002: no
//! install content).

use opts_omsi_dat::{parse_star_table, DatError, EXTENSION};

/// A synthetic star table: CRLF ends, a final line break, four rows with different classes.
fn fixture() -> Vec<u8> {
    "10.5\t-20.25\t1.5\tK\r\n0.27\t89.26\t3.84\tA\r\n359.98\t-88.96\t0\tM\r\n180\t0.5\t2.125\tB\r\n"
        .as_bytes()
        .to_vec()
}

#[test]
fn extension_constant_is_dat() {
    assert_eq!(EXTENSION, "dat");
}

#[test]
fn valid_minimal_file_parses_to_typed_rows_in_order() {
    let table = parse_star_table(&fixture()).expect("synthetic fixture is valid");
    assert_eq!(table.stars.len(), 4);
    let first = &table.stars[0];
    assert_eq!(first.ra, 10.5);
    assert_eq!(first.dec, -20.25);
    assert_eq!(first.brightness, 1.5);
    assert_eq!(first.class, 'K');
    let classes: Vec<char> = table.stars.iter().map(|s| s.class).collect();
    assert_eq!(classes, ['K', 'A', 'M', 'B']);
    assert_eq!(table.stars[2].brightness, 0.0);
}

#[test]
fn lf_line_ends_and_missing_final_line_break_are_accepted() {
    let lf = "1.0\t2.0\t3.0\tG\n4.0\t5.0\t6.0\tF";
    let table = parse_star_table(lf.as_bytes()).expect("LF-only table is valid");
    assert_eq!(table.stars.len(), 2);
    assert_eq!(table.stars[1].class, 'F');
}

#[test]
fn truncated_row_returns_column_count_error_without_panic() {
    let bytes = fixture();
    let cut = &bytes[..bytes.len() - 4]; // drops "\tB\r\n" from the last row
    assert_eq!(
        parse_star_table(cut),
        Err(DatError::ColumnCount { line: 4, found: 3 })
    );
}

#[test]
fn every_prefix_of_the_fixture_parses_or_errors_without_panic() {
    let bytes = fixture();
    for end in 0..=bytes.len() {
        let _ = parse_star_table(&bytes[..end]);
    }
}

#[test]
fn utf16_bom_returns_not_text_at_offset_zero() {
    let mut bytes = vec![0xFF, 0xFE];
    for unit in "1.0\t2.0\t3.0\tK\r\n".encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    assert_eq!(
        parse_star_table(&bytes),
        Err(DatError::NotText {
            offset: 0,
            byte: 0xFF
        })
    );
}

#[test]
fn binary_bytes_return_not_text() {
    let bytes = [0x00u8, 0x01, 0x02, 0x03, 0x04];
    assert_eq!(
        parse_star_table(&bytes),
        Err(DatError::NotText {
            offset: 0,
            byte: 0x00
        })
    );
}

#[test]
fn non_numeric_column_returns_bad_number_with_position() {
    let bytes = b"1.0\t2.0\t3.0\tK\r\nNaN\t2.0\t3.0\tK\r\n";
    assert_eq!(
        parse_star_table(bytes),
        Err(DatError::BadNumber { line: 2, column: 1 })
    );
}

#[test]
fn signs_and_exponents_outside_the_plain_form_are_rejected() {
    for field in ["+1.0", "1e5", "inf", "-", ".", "1.2.3"] {
        let row = format!("{field}\t2.0\t3.0\tK\n");
        assert_eq!(
            parse_star_table(row.as_bytes()),
            Err(DatError::BadNumber { line: 1, column: 1 }),
            "field {field:?}"
        );
    }
}

#[test]
fn class_must_be_one_uppercase_letter() {
    for class in ["k", "KK", "1", ""] {
        let row = format!("1.0\t2.0\t3.0\t{class}\n");
        assert_eq!(
            parse_star_table(row.as_bytes()),
            Err(DatError::BadClass { line: 1 }),
            "class {class:?}"
        );
    }
}

#[test]
fn file_without_rows_returns_empty() {
    assert_eq!(parse_star_table(b""), Err(DatError::Empty));
    assert_eq!(
        parse_star_table(b"\r\n"),
        Err(DatError::ColumnCount { line: 1, found: 1 })
    );
}
