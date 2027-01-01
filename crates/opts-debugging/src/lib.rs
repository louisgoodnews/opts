//! OPTS runtime debugging toolkit (OPTS-152 story D).
//!
//! Story D covers the invariant macros in [`mod@invariant`], crash reports in [`mod@crash`],
//! lightweight timing spans in [`mod@timing`], data-only introspection snapshots in
//! [`mod@introspect`], and named health checks in [`mod@health`].
//!
//! The crate is std-only and depends on no other OPTS crate, so any layer may use it.
//! It sits in layer L0 next to `opts-logging`.
//!
//! The file readers and trace tools stay in `opts-debugger`; this crate is the runtime side.

#![deny(unsafe_code)]
#![warn(missing_docs)]

pub mod crash;
pub mod health;
pub mod introspect;
pub mod invariant;
pub mod timing;

/// `true` when the crate was built with the `invariants` Cargo feature.
///
/// The invariant macros check their condition when this is `true` in any build, or when the
/// build has `debug_assertions` on. The value is read from this crate's own build, so a
/// workspace that enables the feature turns the checks on for every crate that uses the macros.
pub const INVARIANTS_FEATURE: bool = cfg!(feature = "invariants");
