//! OPTS runtime debugging toolkit (ISS-152 story D).
//!
//! Story D has two parts: the invariant macros in [`mod@invariant`] and the crash reports in
//! [`mod@crash`], which a panic hook writes to a file.
//!
//! The crate is std-only and depends on no other OPTS crate, so any layer may use it.
//! It sits in layer L0 next to `opts-logging`. Its first tool is the set of invariant
//! macros in [`mod@invariant`]: [`invariant!`], [`invariant_eq!`] and [`invariant_ne!`].
//!
//! The file readers and trace tools stay in `opts-debugger`; this crate is the runtime side.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod crash;
pub mod invariant;

/// `true` when the crate was built with the `invariants` Cargo feature.
///
/// The invariant macros check their condition when this is `true` in any build, or when the
/// build has `debug_assertions` on. The value is read from this crate's own build, so a
/// workspace that enables the feature turns the checks on for every crate that uses the macros.
pub const INVARIANTS_FEATURE: bool = cfg!(feature = "invariants");
