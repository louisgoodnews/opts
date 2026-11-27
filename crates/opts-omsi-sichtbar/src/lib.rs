//! # OPTS OMSI `.sichtbar` files (`opts-omsi-sichtbar`)
//!
//! Placeholder for the `.sichtbar` reader. The crate exists so the file type has a home before its
//! reader does. Spec: `docs/src/formats/sichtbar.md`. Census: 6 files in the 2026-11-27
//! installation (`docs/knowledge/reports/01-installation-inventory.md`). Reader: ISS-123.
//!
//! No reader yet: this crate has no parsing code and no dependencies.

#![warn(missing_docs)]
#![deny(unsafe_code)]

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "sichtbar";
