//! The host surface: every name a script can use, and the script kinds that own it.
//!
//! This table stands in for the per-object manifest (OPTS-223) until that exists. An item with
//! no owners is available to every kind. A host name owned by another kind is rejected with
//! `C004`; a field outside `writable` is not a declared output and cannot be assigned (`C005`).

use super::catalogue::ITEMS;
use super::ty::{Recv, Ty};
use crate::ScriptKind;

/// How a host name is used.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Sig {
    /// A value read with `.`. `writable` marks a declared output.
    Field {
        /// The type of the value.
        ty: Ty,
        /// Whether a script may assign it.
        writable: bool,
    },
    /// A function, called with arguments of the listed types.
    Method {
        /// The parameter types; `Unknown` accepts any value.
        params: &'static [Ty],
        /// The result type.
        ret: Ty,
    },
}

/// One host name.
#[derive(Debug, Clone, Copy)]
pub struct Item {
    /// The receiver the name is read from.
    pub recv: Recv,
    /// The name as written.
    pub name: &'static str,
    /// The kinds allowed to use it; empty means every kind.
    pub owners: &'static [ScriptKind],
    /// The type or signature.
    pub sig: Sig,
}

/// Finds `name` on `recv`.
#[must_use]
pub fn find(recv: Recv, name: &str) -> Option<&'static Item> {
    ITEMS
        .iter()
        .find(|item| item.recv == recv && item.name == name)
}

/// Whether a script of `kind` may use `item`.
#[must_use]
pub fn owned_by(item: &Item, kind: ScriptKind) -> bool {
    item.owners.is_empty() || item.owners.contains(&kind)
}

/// The word for a kind in messages, such as `object`.
#[must_use]
pub fn kind_word(kind: ScriptKind) -> &'static str {
    match kind {
        ScriptKind::Vehicle => "vehicle",
        ScriptKind::Person => "person",
        ScriptKind::Object => "object",
    }
}
