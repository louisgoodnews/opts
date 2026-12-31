//! The interpreter: runs one chunk under an instruction budget and returns what it buffered.
//!
//! The budget counts instructions. Each instruction runs only while fewer than `budget` have run
//! in this call, so a call with no exit stops after exactly `budget` instructions. Writes and
//! prints are buffered as [`Command`]s; the caller applies them only if the call finishes.

use std::collections::BTreeMap;

use super::code::Chunk;
use super::fault::{Fault, FaultKind};
use super::value::Value;

/// A write the call buffered; applied by the runtime when the call succeeds.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Command {
    /// The new `lit` output.
    SetLit(Value),
    /// A line for the output panel.
    Print(String),
}

/// The result of a call that finished: its buffered commands and the instructions it ran.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Outcome {
    /// The writes, in the order the script made them.
    pub commands: Vec<Command>,
    /// How many instructions ran.
    pub executed: u64,
}

/// The host values a chunk reads: the step, the step length, the object's name and the
/// committed outputs (a read sees the outputs from before the call).
#[derive(Debug, Clone, Copy)]
pub(super) struct Host<'a> {
    /// The fixed step index.
    pub step: i64,
    /// The step length in seconds.
    pub dt: f64,
    /// The object's name.
    pub name: &'a str,
    /// The committed outputs.
    pub outputs: &'a BTreeMap<String, Value>,
}

/// Runs `chunk` on `state` under `budget` instructions.
///
/// # Errors
///
/// Returns the first fault, with its source position and the instructions run before it.
pub(super) fn execute(
    chunk: &Chunk,
    state: &mut [Value],
    host: Host<'_>,
    budget: u64,
) -> Result<Outcome, Fault> {
    let mut machine = Machine {
        state,
        host,
        frame: vec![Value::Nothing; chunk.locals],
        stack: Vec::new(),
        commands: Vec::new(),
        executed: 0,
    };
    let mut pc = 0;
    while let Some(instr) = chunk.code.get(pc) {
        let fault = |kind: FaultKind, executed: u64| Fault {
            kind,
            line: instr.line,
            column: instr.column,
            executed,
        };
        if machine.executed >= budget {
            return Err(fault(FaultKind::Budget(budget), machine.executed));
        }
        machine.executed += 1;
        pc += 1;
        if let Err(kind) = machine.step(&instr.op, &mut pc) {
            return Err(fault(kind, machine.executed));
        }
    }
    Ok(Outcome {
        commands: machine.commands,
        executed: machine.executed,
    })
}

/// The state of one call: the stack, the frame, the buffered commands and the counter.
pub(super) struct Machine<'s, 'a> {
    pub(super) state: &'s mut [Value],
    pub(super) host: Host<'a>,
    pub(super) frame: Vec<Value>,
    pub(super) stack: Vec<Value>,
    pub(super) commands: Vec<Command>,
    pub(super) executed: u64,
}
