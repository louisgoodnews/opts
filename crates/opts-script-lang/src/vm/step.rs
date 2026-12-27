//! The instruction set of the interpreter: one arm per operation, and the jumps.

use super::code::{HostField, Op, LIT};
use super::exec::{Command, Machine};
use super::fault::FaultKind;
use super::ops;
use super::stack::SlotRef;
use super::value::Value;
use crate::Unit;

impl Machine<'_, '_> {
    /// Runs one instruction; `pc` already points past it and a jump moves it.
    pub(super) fn step(&mut self, op: &Op, pc: &mut usize) -> Result<(), FaultKind> {
        match op {
            Op::Push(value) => self.stack.push(value.clone()),
            Op::LoadState(slot) => self.push_slot(SlotRef::State, *slot)?,
            Op::LoadLocal(slot) => self.push_slot(SlotRef::Frame, *slot)?,
            Op::StoreState(slot) => self.pop_slot(SlotRef::State, *slot)?,
            Op::StoreLocal(slot) => self.pop_slot(SlotRef::Frame, *slot)?,
            Op::Host(field) => {
                let value = self.host_value(*field);
                self.stack.push(value);
            }
            Op::SetLit => {
                let value = self.pop()?;
                self.commands.push(Command::SetLit(value));
            }
            Op::Print => {
                let text = self.pop()?.text();
                self.commands.push(Command::Print(text));
            }
            Op::Unary(op) => {
                let operand = self.pop()?;
                self.stack.push(ops::unary(*op, operand)?);
            }
            Op::Binary(op) => {
                let right = self.pop()?;
                let left = self.pop()?;
                self.stack.push(ops::binary(*op, &left, &right)?);
            }
            Op::ExpectFloat => {
                let value = self.pop()?;
                if matches!(value, Value::Int(_)) {
                    return Err(FaultKind::MixedNumbers);
                }
                self.stack.push(value);
            }
            other => self.jump(other, pc)?,
        }
        Ok(())
    }

    /// The jump instructions: conditional jumps pop their test, short-circuit jumps keep it.
    fn jump(&mut self, op: &Op, pc: &mut usize) -> Result<(), FaultKind> {
        match op {
            Op::Jump(target) => *pc = *target,
            Op::JumpIfFalse(target) => {
                if !self.pop_bool()? {
                    *pc = *target;
                }
            }
            Op::ShortAnd(target) => {
                if self.peek_bool()? {
                    self.pop()?;
                } else {
                    *pc = *target;
                }
            }
            Op::ShortOr(target) => {
                if self.peek_bool()? {
                    *pc = *target;
                } else {
                    self.pop()?;
                }
            }
            _ => return Err(FaultKind::Internal("jump instruction")),
        }
        Ok(())
    }

    fn host_value(&self, field: HostField) -> Value {
        match field {
            HostField::Step => Value::Int(self.host.step),
            HostField::Dt => Value::Quantity(self.host.dt, Unit::Second),
            HostField::Name => Value::Str(self.host.name.to_string()),
            HostField::Lit => self
                .host
                .outputs
                .get(LIT)
                .cloned()
                .unwrap_or(Value::Bool(false)),
        }
    }
}
