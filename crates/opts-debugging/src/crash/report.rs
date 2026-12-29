//! Crash report text: the pure builder and the redaction rule for the command line.
//!
//! Nothing in this module touches the file system, the panic hook or the process
//! environment, so the report format can be tested with fixed inputs.

/// The text that replaces a redacted command-line value.
pub const REDACTED: &str = "[redacted]";

/// Name fragments that mark a long flag as carrying a secret; matched case-insensitively.
const SENSITIVE_FRAGMENTS: [&str; 9] = [
    "token",
    "key",
    "secret",
    "password",
    "passwd",
    "auth",
    "credential",
    "cookie",
    "session",
];

/// Where a panic happened, as the panic hook reports it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanicSite<'a> {
    /// The panic message (the payload as text, or a placeholder for other payloads).
    pub message: &'a str,
    /// The source file of the `panic!` call.
    pub file: &'a str,
    /// The line of the `panic!` call.
    pub line: u32,
    /// The column of the `panic!` call.
    pub column: u32,
}

/// Everything a crash report contains, as plain values.
#[derive(Debug, Clone, Copy)]
pub struct ReportInput<'a> {
    /// Seconds since the UNIX epoch when the panic happened.
    pub unix_time: u64,
    /// The process id.
    pub pid: u32,
    /// The crate version the caller passed in.
    pub version: &'a str,
    /// The panic site.
    pub site: PanicSite<'a>,
    /// The raw command line, program name first; redacted by [`build_report`].
    pub args: &'a [String],
    /// The captured backtrace text.
    pub backtrace: &'a str,
    /// The recent log lines, oldest first.
    pub recent: &'a [String],
    /// Redacted configuration lines (`key = value`), when provided by the caller.
    pub config: &'a [String],
}

/// Builds the plain-text crash report.
///
/// Each field starts at column 0 as `name: value`. A value that spans lines continues on
/// indented lines (four spaces). The sections `backtrace:` and `recent log lines:` hold
/// their text indented below the header line.
#[must_use]
pub fn build_report(input: &ReportInput<'_>) -> String {
    let mut out = String::from("opts-debugging crash report\n");
    let site = input.site;
    let location = format!("{}:{}:{}", site.file, site.line, site.column);
    let command_line = redact_args(input.args).join(" ");
    push_field(&mut out, "format", "1");
    push_field(
        &mut out,
        "time (unix seconds)",
        &input.unix_time.to_string(),
    );
    push_field(&mut out, "process id", &input.pid.to_string());
    push_field(&mut out, "version", input.version);
    push_field(&mut out, "message", site.message);
    push_field(&mut out, "location", &location);
    push_field(&mut out, "command line", &command_line);
    push_section(&mut out, "backtrace", input.backtrace);
    push_section(
        &mut out,
        "configuration (redacted)",
        &input.config.join("\n"),
    );
    push_section(
        &mut out,
        "recent log lines (oldest first)",
        &input.recent.join("\n"),
    );
    out
}

/// Formats key-value configuration pairs with sensitive keys replaced by [`REDACTED`].
#[must_use]
pub fn redact_config(entries: &[(String, String)]) -> Vec<String> {
    entries
        .iter()
        .map(|(k, v)| {
            if is_sensitive(k) {
                format!("{k} = {REDACTED}")
            } else {
                format!("{k} = {v}")
            }
        })
        .collect()
}

/// Returns the command line with secrets removed.
///
/// The first entry (the program) is reduced to its file name, so no directory is written.
/// A long flag whose name contains one of the sensitive fragments (`token`, `key`, `secret`,
/// `password`, `passwd`, `auth`, `credential`, `cookie`, `session`) has its value replaced by
/// [`REDACTED`]: `--flag=value` becomes `--flag=[redacted]`, and `--flag value` replaces the next
/// entry unless that entry starts with `--`.
#[must_use]
pub fn redact_args(args: &[String]) -> Vec<String> {
    let mut out = Vec::with_capacity(args.len());
    let mut redact_next = false;
    for (index, arg) in args.iter().enumerate() {
        if index == 0 {
            out.push(program_name(arg));
            continue;
        }
        if redact_next && !arg.starts_with("--") {
            out.push(REDACTED.to_string());
            redact_next = false;
            continue;
        }
        redact_next = false;
        if let Some(name) = arg.strip_prefix("--") {
            match name.split_once('=') {
                Some((flag, _)) if is_sensitive(flag) => {
                    out.push(format!("--{flag}={REDACTED}"));
                    continue;
                }
                Some(_) => {}
                None => redact_next = is_sensitive(name),
            }
        }
        out.push(arg.clone());
    }
    out
}

/// Returns the file name of the program path, or the whole entry when it has none.
fn program_name(arg: &str) -> String {
    std::path::Path::new(arg).file_name().map_or_else(
        || arg.to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Returns `true` when a long flag name contains a sensitive fragment.
fn is_sensitive(flag: &str) -> bool {
    let lower = flag.to_ascii_lowercase();
    SENSITIVE_FRAGMENTS.iter().any(|part| lower.contains(part))
}

/// Writes `name: value`; continuation lines of the value are indented.
fn push_field(out: &mut String, name: &str, value: &str) {
    let mut lines = value.lines();
    out.push_str(name);
    out.push_str(": ");
    out.push_str(lines.next().unwrap_or(""));
    out.push('\n');
    for line in lines {
        push_indented(out, line);
    }
}

/// Writes `name:` and the value indented below it.
fn push_section(out: &mut String, name: &str, value: &str) {
    out.push_str(name);
    out.push_str(":\n");
    for line in value.lines() {
        push_indented(out, line);
    }
}

/// Writes one line indented by four spaces.
fn push_indented(out: &mut String, line: &str) {
    out.push_str("    ");
    out.push_str(line);
    out.push('\n');
}
