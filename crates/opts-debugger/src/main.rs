//! `opts-debugger` command-line entry point.
//!
//! `opts-debugger frames <file>` reads a frame-time file and prints its summary (OPTS-096 stage 4).
//! `opts-debugger escapes <logfile>` reads a game log and tallies its rejected path escapes
//! (the `opts_omsi_reader::escape` events of OPTS-109). Both binaries only read; the library parses
//! the text and renders the report, with no I/O.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand, ValueEnum};
use opts_debugger::escapes::{escapes_report, Format as EscapeFormat};
use opts_debugger::frames::{frames_report, Format};
use opts_debugger::DebuggerError;

/// The development toolkit for OPTS.
#[derive(Parser)]
#[command(
    name = "opts-debugger",
    version,
    about = "Reads and summarises the files of an OPTS run"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Summarise a frame-time file: percentiles, the 1 % low, the worst frames and windows.
    Frames(FramesArgs),
    /// Tally the rejected path escapes of a game log: the count, the distinct references and the
    /// directories they were resolved from. Reads the log only.
    Escapes(EscapesArgs),
}

#[derive(Args)]
struct EscapesArgs {
    /// The game log (the text format of `opts-logging`, for example `opts.log`).
    logfile: PathBuf,
    /// The output format.
    #[arg(long, value_enum, default_value_t = EscapeFormatArg::Table)]
    format: EscapeFormatArg,
}

/// The `escapes --format` values.
#[derive(Clone, Copy, ValueEnum)]
enum EscapeFormatArg {
    /// A plain-text table.
    Table,
    /// Comma-separated rows: `kind,value,count`.
    Csv,
}

impl From<EscapeFormatArg> for EscapeFormat {
    fn from(arg: EscapeFormatArg) -> Self {
        match arg {
            EscapeFormatArg::Table => EscapeFormat::Table,
            EscapeFormatArg::Csv => EscapeFormat::Csv,
        }
    }
}

#[derive(Args)]
struct FramesArgs {
    /// The frame-time file.
    file: PathBuf,
    /// The input format: the OPTS_DBG_FRAMES CSV, the OPTS_STREAM_TRACE JSON lines, or the
    /// OPTS_REFLECT_STATS summary.
    #[arg(long, value_enum, default_value_t = FormatArg::Csv)]
    format: FormatArg,
    /// The number of worst frames to list.
    #[arg(long, default_value_t = 10)]
    worst: u64,
    /// The number of frames per window row.
    #[arg(long, default_value_t = 600, value_parser = clap::value_parser!(u64).range(1..))]
    window: u64,
}

/// The `--format` values.
#[derive(Clone, Copy, ValueEnum)]
enum FormatArg {
    /// The OPTS_DBG_FRAMES CSV.
    Csv,
    /// The OPTS_STREAM_TRACE JSON lines.
    Jsonl,
    /// The OPTS_REFLECT_STATS summary.
    Reflect,
}

impl From<FormatArg> for Format {
    fn from(arg: FormatArg) -> Self {
        match arg {
            FormatArg::Csv => Format::Csv,
            FormatArg::Jsonl => Format::Jsonl,
            FormatArg::Reflect => Format::Reflect,
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("{err}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), DebuggerError> {
    match cli.command {
        Command::Frames(args) => frames(&args),
        Command::Escapes(args) => escapes(&args),
    }
}

fn escapes(args: &EscapesArgs) -> Result<(), DebuggerError> {
    // A log may hold bytes that are not UTF-8; the escape lines are ASCII, so a lossy read is safe.
    let bytes = std::fs::read(&args.logfile).map_err(|source| DebuggerError::Read {
        path: args.logfile.clone(),
        source,
    })?;
    print!(
        "{}",
        escapes_report(&String::from_utf8_lossy(&bytes), args.format.into())
    );
    Ok(())
}

fn frames(args: &FramesArgs) -> Result<(), DebuggerError> {
    let text = std::fs::read_to_string(&args.file).map_err(|source| DebuggerError::Read {
        path: args.file.clone(),
        source,
    })?;
    let worst = usize::try_from(args.worst).unwrap_or(usize::MAX);
    let window = usize::try_from(args.window).unwrap_or(usize::MAX);
    print!(
        "{}",
        frames_report(&text, args.format.into(), worst, window)?
    );
    Ok(())
}
