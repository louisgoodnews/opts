//! Helpers of `dry_run_test`: the silent server, running the binary, and the arguments that fill
//! every required parameter of a table entry.

use std::net::TcpListener;
use std::process::{Command, Output};

use opts_cli::commands::{CommandSpec, COMMANDS};
use opts_cli::group::CommandGroup;

/// A listener on a free port that the test never accepts from.
pub fn silent_server() -> TcpListener {
    let listener = TcpListener::bind(("127.0.0.1", 0)).expect("bind");
    listener.set_nonblocking(true).expect("nonblocking");
    listener
}

/// Runs the built `opts-cli` with `--port` set to `port` and the given arguments.
pub fn run(port: u16, args: &[String]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_opts-cli"))
        .args(["--port", &port.to_string()])
        .args(args)
        .output()
        .expect("run opts-cli")
}

/// One value for a parameter of type `kind`: the first enum value when there is one.
fn sample(kind: char, rest: &str) -> String {
    if let Some((_, values)) = rest.split_once('[') {
        if let Some(first) = values.split(['|', ']']).find(|v| !v.is_empty()) {
            return first.to_string();
        }
    }
    match kind {
        'i' | 'f' => "1".into(),
        'b' => "true".into(),
        'j' => "{}".into(),
        _ => "x".into(),
    }
}

/// Command words that fill every required parameter of `spec`: positional values in order, the
/// others as `--name value`. Optional parameters are left out.
fn required_words(spec: &CommandSpec) -> Vec<String> {
    let mut positional: Vec<(usize, String)> = Vec::new();
    let mut named: Vec<String> = Vec::new();
    for decl in spec.params.split_whitespace() {
        let head = decl.split('=').next().unwrap_or(decl);
        let Some((name, rest)) = head.split_once(':') else {
            continue;
        };
        if rest.contains('?') {
            continue;
        }
        let kind = rest.chars().next().unwrap_or('s');
        let value = sample(kind, rest);
        match rest.split_once('@') {
            Some((_, at)) => positional.push((at.parse().expect("position"), value)),
            None => named.extend([format!("--{name}"), value]),
        }
    }
    positional.sort();
    let mut words: Vec<String> = positional.into_iter().map(|(_, v)| v).collect();
    words.extend(named);
    words
}

/// Arguments of a dry run of `spec` in the given output format.
pub fn dry_args(spec: &CommandSpec, format: &str) -> Vec<String> {
    let mut args = vec![
        "--dry-run".to_string(),
        "--format".to_string(),
        format.to_string(),
        spec.method.to_string(),
    ];
    args.extend(required_words(spec));
    args
}

/// The table entries a dry run can be checked on: not `batch`, which reads stdin, and not
/// `version`, a local group that answers without a request (see `group.rs`).
pub fn dry_runnable() -> impl Iterator<Item = &'static CommandSpec> {
    COMMANDS
        .iter()
        .filter(|c| c.method != "batch" && CommandGroup::from_word(c.method).is_none())
}
