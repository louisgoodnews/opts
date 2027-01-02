//! Unit tests of `opts-sim-script/src/strings.rs`.

use super::*;

#[test]
fn set_length_keeps_first_or_last_characters() {
    assert_eq!(left("abcdef", 2), "ab");
    assert_eq!(left("ab", 4), "ab  ");
    assert_eq!(right("abcdef", 1), "f");
    assert_eq!(right("ab", 4), "  ab");
    assert_eq!(centre("ab", 6), "  ab  ");
    assert_eq!(centre("abcde", 3), "bcd");
}

#[test]
fn int_to_str_enh_pads_with_the_format_character() {
    assert_eq!(int_enh(7.0, "02"), "07");
    assert_eq!(int_enh(7.0, " 3"), "  7");
    assert_eq!(int_enh(-7.9, "03"), "-07");
    assert_eq!(int_enh(12345.0, "02"), "12345");
}
