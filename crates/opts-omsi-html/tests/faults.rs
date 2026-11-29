//! Malformed input: truncation, mismatched and unclosed tags, unterminated constructs. None of
//! these may panic.

mod common;

use common::fixture;
use opts_omsi_html::{parse, HtmlError, MalformedKind};

#[test]
fn every_proper_prefix_of_the_fixture_is_an_error_and_none_panics() {
    let bytes = fixture();
    for n in 0..bytes.len() {
        assert!(
            parse(&bytes[..n]).is_err(),
            "prefix of {n} bytes must not parse as a whole page"
        );
    }
}

#[test]
fn truncated_inside_a_start_tag_is_malformed_at_its_line() {
    let bytes = fixture();
    let cut = bytes
        .windows(3)
        .position(|w| w == b"<p ")
        .expect("fixture has the paragraph")
        + 4; // "<p c" with no closing bracket
    match parse(&bytes[..cut]) {
        Err(HtmlError::Malformed {
            line,
            kind: MalformedKind::UnterminatedTag,
        }) => assert_eq!(line, 8),
        other => panic!("expected UnterminatedTag, got {other:?}"),
    }
}

#[test]
fn mismatched_end_tag_is_malformed_with_both_names() {
    match parse(b"<html>\n<body><p>text</div></body></html>") {
        Err(HtmlError::Malformed {
            line,
            kind: MalformedKind::MismatchedEndTag { expected, found },
        }) => {
            assert_eq!(line, 2);
            assert_eq!(expected, "p");
            assert_eq!(found, "div");
        }
        other => panic!("expected MismatchedEndTag, got {other:?}"),
    }
}

#[test]
fn end_tag_with_nothing_open_is_malformed() {
    assert!(matches!(
        parse(b"<html></html></body>"),
        Err(HtmlError::Malformed {
            kind: MalformedKind::UnexpectedEndTag { .. },
            ..
        })
    ));
}

#[test]
fn element_open_at_end_of_file_is_malformed() {
    match parse(b"<html><body><p>cut") {
        Err(HtmlError::Malformed {
            kind: MalformedKind::UnclosedElement { name },
            ..
        }) => assert_eq!(name, "p"), // the innermost open element is reported
        other => panic!("expected UnclosedElement, got {other:?}"),
    }
}

#[test]
fn unterminated_script_is_malformed() {
    assert!(matches!(
        parse(b"<html><body><script>var x = 1;</body></html>"),
        Err(HtmlError::Malformed {
            kind: MalformedKind::UnterminatedRawText { .. },
            ..
        })
    ));
}

#[test]
fn unterminated_comment_is_malformed() {
    assert!(matches!(
        parse(b"<html><!-- never closed"),
        Err(HtmlError::Malformed {
            kind: MalformedKind::UnterminatedComment,
            ..
        })
    ));
}
