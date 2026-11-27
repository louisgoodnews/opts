//! # OPTS OMSI `.itx` files (`opts-omsi-itx`)
//!
//! Placeholder for the `.itx` reader. The crate exists so the file type has a home before its
//! reader does. Spec: `docs/src/formats/itx.md`. Census: 10 files in the 2026-11-27
//! installation (`docs/knowledge/reports/01-installation-inventory.md`). Reader: ISS-120.
//!
//! No reader yet: this crate has no parsing code and no dependencies.

#![warn(missing_docs)]
#![deny(unsafe_code)]

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "itx";
