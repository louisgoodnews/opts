//! The `log` group (ISS-192): `opts-cli log tail <file> [lines]` prints the last lines of a log
//! file. It reads only that file, so it works with no control server running. Changing log levels
//! is not local: the game holds the logger, so that stays the server method `log.filter`.

use serde_json::json;

use crate::exit;
use crate::output::{render_result, OutputMode};
use crate::run::out;

/// Lines printed when no count is given.
pub const DEFAULT_LINES: usize = 20;

/// The last `n` lines of `text`, in order; all of them when there are fewer.
#[must_use]
pub fn last_lines(text: &str, n: usize) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].to_vec()
}

/// Runs `log` with the words after the group name. Returns the process exit code.
#[must_use]
pub fn run(mode: OutputMode, rest: &[String]) -> u8 {
    match rest.first().map(String::as_str) {
        Some("tail") => tail(mode, &rest[1..]),
        Some(other) => {
            errln!("unknown log command `{other}`; the only one here is `log tail`");
            exit::USAGE
        }
        None => {
            errln!("usage: opts-cli log tail <file> [lines]");
            exit::USAGE
        }
    }
}

fn tail(mode: OutputMode, args: &[String]) -> u8 {
    let (path, count) = match args {
        [path] => (path, DEFAULT_LINES),
        [path, n] => match n.parse::<usize>() {
            Ok(n) => (path, n),
            Err(_) => {
                errln!("`{n}` is not a line count");
                return exit::USAGE;
            }
        },
        _ => {
            errln!("usage: opts-cli log tail <file> [lines]");
            return exit::USAGE;
        }
    };
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => {
            errln!("cannot read {path}: {e}");
            return exit::FAILURE;
        }
    };
    let lines = last_lines(&text, count);
    match mode {
        OutputMode::Json => {
            if let Some(text) = render_result(mode, "log.tail", &json!({ "lines": lines })) {
                out(&text);
            }
        }
        OutputMode::Human => {
            for line in lines {
                out(line);
            }
        }
        OutputMode::Quiet => {}
    }
    exit::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_lines_keep_their_order() {
        assert_eq!(last_lines("a\nb\nc\nd", 2), vec!["c", "d"]);
    }

    #[test]
    fn asking_for_more_lines_than_there_are_returns_all() {
        assert_eq!(last_lines("a\nb", 10), vec!["a", "b"]);
    }

    #[test]
    fn a_missing_file_is_a_failure() {
        let rest = vec!["tail".to_string(), "/no/such/opts.log".to_string()];
        assert_eq!(run(OutputMode::Human, &rest), exit::FAILURE);
    }

    #[test]
    fn a_bad_count_is_a_usage_error() {
        let rest = vec!["tail".to_string(), "x.log".to_string(), "many".to_string()];
        assert_eq!(run(OutputMode::Human, &rest), exit::USAGE);
    }

    #[test]
    fn an_unknown_log_command_is_a_usage_error() {
        let rest = vec!["level".to_string()];
        assert_eq!(run(OutputMode::Human, &rest), exit::USAGE);
    }
}
