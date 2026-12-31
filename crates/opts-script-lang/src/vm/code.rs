//! The bytecode: instructions, the chunks of the state initialisers and of each `on` block, and
//! the compiled program of one script.

use super::value::Value;
use crate::{BinaryOp, ScriptKind, Span, UnaryOp};

/// The name of the output the object kind writes, `lit`.
pub const LIT: &str = "lit";

/// The `on` blocks the VM can run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// `on spawn`
    Spawn,
    /// `on tick(ctx)`
    Tick,
}

impl Event {
    /// The name as written after `on`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Spawn => "spawn",
            Self::Tick => "tick",
        }
    }
}

/// A host value an instruction reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostField {
    /// The fixed step index, `ctx.step`.
    Step,
    /// The step length in seconds, `ctx.dt`.
    Dt,
    /// The object's name, `self.name`.
    Name,
    /// The committed value of the `lit` output, `self.lit`.
    Lit,
}

/// One VM instruction, with the source position it was compiled from.
#[derive(Debug, Clone, PartialEq)]
pub struct Instr {
    /// What it does.
    pub op: Op,
    /// Line of the source, counted from 1.
    pub line: u32,
    /// Column of the source, counted from 1.
    pub column: u32,
}

impl Instr {
    /// An instruction compiled from `span`.
    #[must_use]
    pub fn new(op: Op, span: Span) -> Self {
        Self {
            op,
            line: span.line,
            column: span.column,
        }
    }
}

/// The operations of the stack machine. Jump targets are instruction indices.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    /// Pushes a constant.
    Push(Value),
    /// Pushes a state variable.
    LoadState(usize),
    /// Pops a value into a state variable.
    StoreState(usize),
    /// Pushes a frame slot.
    LoadLocal(usize),
    /// Pops a value into a frame slot.
    StoreLocal(usize),
    /// Pushes a host value.
    Host(HostField),
    /// Pops a value and buffers it as the new `lit`.
    SetLit,
    /// Pops a value and buffers it as a printed line.
    Print,
    /// Replaces the top value with the result of a unary operator.
    Unary(UnaryOp),
    /// Pops two values and pushes the result of a binary operator.
    Binary(BinaryOp),
    /// Faults if the value on top is an `int`; a `float` declaration takes only a `float`.
    ExpectFloat,
    /// Jumps if the popped boolean is false.
    JumpIfFalse(usize),
    /// Jumps if the boolean on top is false, keeping it; otherwise pops it.
    ShortAnd(usize),
    /// Jumps if the boolean on top is true, keeping it; otherwise pops it.
    ShortOr(usize),
    /// Jumps unconditionally.
    Jump(usize),
}

/// A run of instructions with the number of frame slots it needs.
#[derive(Debug, Clone, PartialEq)]
pub struct Chunk {
    /// The instructions, in order.
    pub code: Vec<Instr>,
    /// How many frame slots the chunk's `let`s use.
    pub locals: usize,
}

/// The code of one `on` block.
#[derive(Debug, Clone, PartialEq)]
pub struct Hook {
    /// The event that runs it.
    pub event: Event,
    /// The instructions.
    pub chunk: Chunk,
}

/// A compiled script: its state initialisers, its hooks and its declared outputs.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    /// The file it came from, for diagnostics.
    pub file: String,
    /// The quoted name after the kind.
    pub name: String,
    /// The kind the script attaches to.
    pub kind: ScriptKind,
    /// How many state slots the script has.
    pub state_count: usize,
    /// Evaluates the state `let`s in order.
    pub init: Chunk,
    /// The `on` blocks, in source order.
    pub hooks: Vec<Hook>,
    /// The declared outputs with their starting values.
    pub outputs: Vec<(String, Value)>,
}

impl Program {
    /// The events the script has a block for, in source order.
    #[must_use]
    pub fn events(&self) -> Vec<Event> {
        self.hooks.iter().map(|hook| hook.event).collect()
    }
}
