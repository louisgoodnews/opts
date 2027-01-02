//! Unit tests of `opts-sim-script/src/lexer.rs`.

use super::*;

fn texts(s: &str) -> Vec<String> {
    tokenize(s).into_iter().map(|t| t.text).collect()
}

#[test]
fn comments_run_to_end_of_line_and_may_trail_code() {
    assert!(tokenize("'only a comment").is_empty());
    assert_eq!(texts("1 2 + 'sum\n3"), ["1", "2", "+", "3"]);
}

#[test]
fn quoted_strings_are_single_tokens() {
    let t = tokenize("\"a b\" \"\" x");
    assert_eq!(t.len(), 3);
    assert!(t[0].is_string && t[0].text == "a b");
    assert!(t[1].is_string && t[1].text.is_empty());
    assert!(!t[2].is_string);
}

#[test]
fn lines_are_tracked() {
    let t = tokenize("a\n\nb c");
    assert_eq!(t.iter().map(|t| t.line).collect::<Vec<_>>(), [1, 3, 3]);
}
