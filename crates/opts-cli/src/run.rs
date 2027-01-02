//! Entry point logic of the `opts-cli` binary: argument handling, command execution, batch mode.

use std::time::Duration;

use clap::{Parser, ValueEnum};

use crate::client::{Client, ClientConfig};
use crate::output::OutputMode;
use crate::protocol::DEFAULT_PORT;

mod batch;
mod dry_run;
mod execute;
mod method;
mod token;
use batch::run_batch;
use execute::print_list;
pub use execute::{execute, execute_with};

/// The output format chosen with `--format` (or its alias `--json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Format {
    /// Readable text (the default).
    Human,
    /// One JSON document per result, `{"result": …}` or `{"error": {…}}`.
    Json,
}

/// Remote control of a running OPTS instance.
///
/// Exit codes (see [`crate::exit`]): 0 success, 1 failure, 2 usage error, 3 connection error,
/// 4 protocol error.
#[derive(Parser, Debug, Clone)]
#[command(name = "opts-cli", version, about, trailing_var_arg = true)]
pub struct Cli {
    /// Host of the control server.
    #[arg(long, default_value = "127.0.0.1")]
    pub host: String,
    /// Port of the control server.
    #[arg(long, default_value_t = DEFAULT_PORT)]
    pub port: u16,
    /// Refused: the token is not read from the command line (OPTS-004). Set `OPTS_CLI_TOKEN` or
    /// pass `--token-file`.
    #[arg(long = "token", value_name = "TOKEN", hide = true)]
    pub token_argv: Option<String>,
    /// File whose first line is the token of the server (alternative to `OPTS_CLI_TOKEN`).
    #[arg(long, value_name = "PATH")]
    pub token_file: Option<std::path::PathBuf>,
    /// The token, resolved by [`Cli::resolve_token`]; not a flag.
    #[arg(skip)]
    pub token: Option<String>,
    /// Output format: `human` (default) or `json` (one JSON document per result).
    #[arg(long, value_enum, value_name = "FORMAT", conflicts_with = "json")]
    pub format: Option<Format>,
    /// Alias for `--format json`.
    #[arg(long, conflicts_with = "format")]
    pub json: bool,
    /// Print nothing on success.
    #[arg(long, short)]
    pub quiet: bool,
    /// Print the request each command would send (method and parameters) and exit 0, without
    /// connecting. Put it before the command. See `dry_run`.
    #[arg(long)]
    pub dry_run: bool,
    /// Connect/read timeout in milliseconds.
    #[arg(long, default_value_t = 10_000)]
    pub timeout_ms: u64,
    /// Command and its arguments: `state`, `input.key W --duration 2000`, `batch`, `repl`, `list`.
    #[arg(allow_hyphen_values = true)]
    pub words: Vec<String>,
}

impl Cli {
    /// The output mode selected by the flags.
    #[must_use]
    pub fn mode(&self) -> OutputMode {
        if self.json || self.format == Some(Format::Json) {
            OutputMode::Json
        } else if self.quiet {
            OutputMode::Quiet
        } else {
            OutputMode::Human
        }
    }

    /// The connection settings selected by the flags.
    #[must_use]
    pub fn config(&self) -> ClientConfig {
        ClientConfig {
            host: self.host.clone(),
            port: self.port,
            token: self.token.clone(),
            timeout: Duration::from_millis(self.timeout_ms),
        }
    }
}

/// Prints a line to stdout and ignores a closed pipe (`opts-cli … | head`).
pub fn out(text: &str) {
    use std::io::Write;
    let _ = writeln!(std::io::stdout(), "{text}");
}

/// Runs the CLI and returns the exit code.
pub fn run(cli: &Cli) -> u8 {
    let mode = cli.mode();
    let first = cli.words.first().map(String::as_str);
    match first {
        Some("list") => {
            print_list();
            crate::exit::SUCCESS
        }
        Some("repl") if cli.dry_run => {
            errln!("`repl` is interactive and cannot be a dry run");
            crate::exit::USAGE
        }
        Some("repl") => crate::repl::run_repl(Client::new(cli.config()), mode),
        Some("batch") => run_batch(&mut Client::new(cli.config()), mode, cli.dry_run),
        Some("watch") => {
            errln!("`watch` needs the event stream, which protocol 1.0 does not have yet");
            crate::exit::FAILURE
        }
        _ => execute_with(
            &mut Client::new(cli.config()),
            mode,
            &cli.words,
            cli.dry_run,
        ),
    }
}

#[cfg(test)]
#[path = "run/tests/unit.rs"]
mod tests;
