//! Process exit codes of `opts-cli`, defined in one place.
//!
//! The codes follow the standard-crates rule of the project template: `0` success, `1` failure,
//! `2` usage error, and the further codes below. The same table is documented in
//! `docs/crates/opts-cli-exit-codes-and-output.md`; change both together.

/// The command succeeded.
pub const SUCCESS: u8 = 0;
/// The command ran and failed: the server answered with an error, or the feature is unavailable.
pub const FAILURE: u8 = 1;
/// The command line or its input is wrong: no command, bad arguments, malformed batch input.
pub const USAGE: u8 = 2;
/// No connection to the control server could be made or kept.
pub const CONNECTION: u8 = 3;
/// The server's reply was not valid protocol (not JSON-RPC, or the id does not match).
pub const PROTOCOL: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_the_documented_ones() {
        assert_eq!(
            [SUCCESS, FAILURE, USAGE, CONNECTION, PROTOCOL],
            [0, 1, 2, 3, 4]
        );
    }
}
