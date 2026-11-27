//! # OPTS OMSI `.kyb` files (`opts-omsi-kyb`)
//!
//! Placeholder for the `.kyb` reader. The crate exists so the file type has a home before its
//! reader does. Spec: `docs/src/formats/kyb.md`. Census: 2 files in the 2026-11-27
//! installation (`docs/knowledge/reports/01-installation-inventory.md`). Reader: ISS-117.
//!
//! No reader yet: this crate has no parsing code and no dependencies.

#![warn(missing_docs)]
#![deny(unsafe_code)]

/// The file extension this crate is for, without the dot.
pub const EXTENSION: &str = "kyb";
