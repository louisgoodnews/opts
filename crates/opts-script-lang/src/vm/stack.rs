//! The stack and the variable slots of the interpreter: pops, peeks and slot access.

use super::exec::Machine;
use super::fault::FaultKind;
use super::value::{store, Value};

/// Which variable table an instruction reads or writes.
#[derive(Debug, Clone, Copy)]
pub(super) enum SlotRef {
    /// The script state.
    State,
    /// The frame of the chunk being run.
    Frame,
}

impl Machine<'_, '_> {
    pub(super) fn push_slot(&mut self, from: SlotRef, slot: usize) -> Result<(), FaultKind> {
        let value = self.slot(from, slot)?.clone();
        self.stack.push(value);
        Ok(())
    }

    pub(super) fn pop_slot(&mut self, into: SlotRef, slot: usize) -> Result<(), FaultKind> {
        let value = self.pop()?;
        store(self.slot_mut(into, slot)?, value)?;
        Ok(())
    }

    pub(super) fn slot(&self, from: SlotRef, slot: usize) -> Result<&Value, FaultKind> {
        let found = match from {
            SlotRef::State => self.state.get(slot),
            SlotRef::Frame => self.frame.get(slot),
        };
        found.ok_or(FaultKind::Internal("variable slot"))
    }

    pub(super) fn slot_mut(&mut self, into: SlotRef, slot: usize) -> Result<&mut Value, FaultKind> {
        let found = match into {
            SlotRef::State => self.state.get_mut(slot),
            SlotRef::Frame => self.frame.get_mut(slot),
        };
        found.ok_or(FaultKind::Internal("variable slot"))
    }

    pub(super) fn pop(&mut self) -> Result<Value, FaultKind> {
        self.stack.pop().ok_or(FaultKind::Internal("empty stack"))
    }

    pub(super) fn pop_bool(&mut self) -> Result<bool, FaultKind> {
        match self.pop()? {
            Value::Bool(value) => Ok(value),
            _ => Err(FaultKind::Internal("boolean test")),
        }
    }

    pub(super) fn peek_bool(&self) -> Result<bool, FaultKind> {
        match self.stack.last() {
            Some(Value::Bool(value)) => Ok(*value),
            _ => Err(FaultKind::Internal("boolean test")),
        }
    }

}
