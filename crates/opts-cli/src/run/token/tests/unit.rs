//! Unit tests of `opts-cli/src/run/token.rs`.

use super::*;
use clap::Parser;

#[test]
fn the_old_token_flag_is_refused() {
    let mut cli = Cli::try_parse_from(["opts-cli", "--token", "x", "ping"]).expect("parse");
    let err = cli.resolve_token().expect_err("argv token refused");
    assert!(err.contains("--token is refused"), "{err}");
    assert_eq!(cli.token, None);
}

#[test]
fn auth_with_an_argument_is_refused_and_without_one_allowed() {
    assert!(auth_argument_error("auth", &["secret".to_string()]).is_some());
    assert!(auth_argument_error("auth", &[]).is_none());
    assert!(auth_argument_error("ping", &["x".to_string()]).is_none());
}
