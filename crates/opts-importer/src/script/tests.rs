//! Tests of the script set inputs against the parser's own output.

use super::*;

const CONST: &[u8] = b"Abblendlicht: 35W\r\n[const]\r\nfoo\r\n0.35\r\n.....\r\n[newcurve]\r\nretarder\r\n[pnt]\r\n20\r\n388\r\n[pnt]\r\n10\r\n194\r\n";

#[test]
fn a_constfile_yields_the_parser_scalars_curves_and_warnings() {
    let data = constfile_data(CONST);
    let parsed = ConstFile::parse(CONST);
    assert_eq!(data.scalars, parsed.scalars);
    assert_eq!(data.warnings, parsed.warnings);
    assert_eq!(data.scalars, vec![("foo".to_owned(), 0.35)]);
    assert_eq!(
        data.curves,
        vec![("retarder".to_owned(), vec![(10.0, 194.0), (20.0, 388.0)])]
    );
}

#[test]
fn a_varlist_yields_the_parser_names_in_order() {
    let bytes = b"speed\r\n\r\n  brake \r\n";
    assert_eq!(varlist_names(bytes), VarList::parse(bytes).names);
    assert_eq!(varlist_names(bytes), ["speed", "brake"]);
}

#[test]
fn a_utf16_script_decodes_to_the_same_text_as_the_parser() {
    let mut bytes = vec![0xFF, 0xFE];
    for u in "x = 1;\n".encode_utf16() {
        bytes.extend_from_slice(&u.to_le_bytes());
    }
    assert_eq!(script_text(&bytes), decode_bytes(&bytes));
    assert_eq!(script_text(&bytes), "x = 1;\n");
}
