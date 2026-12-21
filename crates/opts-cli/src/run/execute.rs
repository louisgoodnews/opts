//! Running one command: local groups, the protocol call and its output, or the dry-run report.

use std::time::Duration;

use crate::client::{Client, ClientError};
use crate::commands::{build_params, find, COMMANDS};
use crate::group::CommandGroup;
use crate::output::{render_error, render_result, OutputMode};

use super::dry_run;
use super::method::{apply_cli_defaults, is_slow, split_method};
use super::{out, token};

/// Runs one command from words and prints the outcome; returns the process exit code.
pub fn execute(client: &mut Client, mode: OutputMode, words: &[String]) -> u8 {
    execute_with(client, mode, words, false)
}

/// Like [`execute`]; with `dry` the request is printed instead of sent (see `dry_run`).
pub fn execute_with(client: &mut Client, mode: OutputMode, words: &[String], dry: bool) -> u8 {
    if let Some(group) = words
        .first()
        .map(String::as_str)
        .and_then(CommandGroup::from_word)
    {
        return group.run(mode, &words[1..], client.config());
    }
    let Some((method, rest)) = split_method(words) else {
        errln!("no command given; try `opts-cli list`");
        return crate::exit::USAGE;
    };
    let method = method.as_str();
    if let Some(e) = token::auth_argument_error(method, rest) {
        errln!("{e}");
        return crate::exit::USAGE;
    }
    let params = match find(method) {
        Some(spec) => build_params(spec, rest),
        None => build_params(&crate::commands::generic_spec(), rest),
    };
    let params = match params {
        Ok(p) => p,
        Err(e) => {
            errln!("{e}");
            return crate::exit::USAGE;
        }
    };
    let mut params = params;
    apply_cli_defaults(method, &mut params);
    if dry {
        if let Some(text) = dry_run::render(mode, method, &params) {
            out(&text);
        }
        return crate::exit::SUCCESS;
    }
    if is_slow(method) {
        client.set_read_timeout(Duration::from_secs(120));
    }
    match client.call(method, params) {
        Ok(result) => {
            if let Some(text) = render_result(mode, method, &result) {
                out(&text);
            }
            crate::exit::SUCCESS
        }
        Err(ClientError::Rpc(e)) => {
            errln!("{}", render_error(mode, &e));
            crate::exit::FAILURE
        }
        Err(e) => {
            errln!("{e}");
            e.exit_code()
        }
    }
}

pub(super) fn print_list() {
    let mut group = "";
    for c in COMMANDS {
        if c.group != group {
            group = c.group;
            out(&format!("\n{group}"));
        }
        out(&format!("  {:<22} {}", c.method, c.summary));
    }
}
