//! # OPTS Bevy core (`opts-bevy-core`)
//!
//! The lower Bevy facade of OPTS (OPTS-127, owner's choice of option (a), 2026-11-30).
//!
//! `opts-bevy` re-exports this crate and depends on the Bevy leaf crates, so the leaves cannot
//! import through `opts-bevy` (a cycle). They import Bevy through this crate instead. This crate
//! depends on no workspace crate. It is the only crate below `opts-bevy` that declares `bevy`.
//!
//! Use `opts_bevy_core::bevy::...` in place of `bevy::...`. Derives of `Component`, `Resource`
//! and the other Bevy derive macros do not work here (the derive resolves its paths through the
//! manifest of the crate that uses it), so write those trait impls by hand, through the same paths.

pub use bevy;

pub mod resource_marker;
