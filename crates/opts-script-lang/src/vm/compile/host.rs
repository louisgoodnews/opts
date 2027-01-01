//! The host surface of the VM: which host items each script kind can read and write.
//!
//! Only the object kind has items in this slice. Vehicles and persons wait for the decision in
//! OPTS-246; until then their host items are reported as unsupported, never run.

use super::super::code::{HostField, LIT};
use super::super::value::Value;
use crate::ScriptKind;

/// The receiver a host item is read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum HostRecv {
    /// The script's own object, `self`.
    SelfRef,
    /// The context a tick handler receives.
    Context,
}

/// The host field read as `recv.name` by a script of `kind`, if the VM runs it.
pub(super) fn read(kind: ScriptKind, recv: HostRecv, name: &str) -> Option<HostField> {
    match (recv, name) {
        (HostRecv::Context, "step") => Some(HostField::Step),
        (HostRecv::Context, "dt") => Some(HostField::Dt),
        (HostRecv::SelfRef, "name") if kind == ScriptKind::Object => Some(HostField::Name),
        (HostRecv::SelfRef, "lit") if kind == ScriptKind::Object => Some(HostField::Lit),
        _ => None,
    }
}

/// Whether `recv.name = value` writes a declared output of a script of `kind`.
pub(super) fn writes_lit(kind: ScriptKind, recv: HostRecv, name: &str) -> bool {
    kind == ScriptKind::Object && recv == HostRecv::SelfRef && name == LIT
}

/// The outputs a script of `kind` declares, with their starting values.
pub(super) fn outputs(kind: ScriptKind) -> Vec<(String, Value)> {
    if kind == ScriptKind::Object {
        vec![(LIT.to_string(), Value::Bool(false))]
    } else {
        Vec::new()
    }
}
