//! The compiler: a checked syntax tree becomes a [`Program`].
//!
//! The state `let`s compile into the init chunk and each `on` block into a hook chunk. Names are
//! resolved here: a local is a frame slot, a state variable a state slot, and a host object
//! (`self`, the `ctx` of a tick) has no slot. A host item outside [`host`] is reported as
//! `Unsupported`, not guessed at.

mod expr;
mod host;
mod stmt;

use std::collections::HashMap;

use super::code::{Chunk, Event, Hook, Instr, Op, Program};
use crate::{Diagnostic, ErrorCode, Handler, HandlerKind, Script, ScriptKind, Severity, Span};
use host::HostRecv;

/// What a name stands for in the code being compiled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Binding {
    /// A frame slot of the current chunk.
    Local(usize),
    /// A slot of the script state.
    State(usize),
    /// A host object, such as `self` or the `ctx` of a tick.
    Handle(HostRecv),
}

/// The state of one compilation: the scopes, the chunk being built and the diagnostics.
struct Compiler {
    file: String,
    kind: ScriptKind,
    /// Index 0 holds the state; each block and handler pushes a scope.
    scopes: Vec<HashMap<String, Binding>>,
    code: Vec<Instr>,
    locals: usize,
    state_count: usize,
    diagnostics: Vec<Diagnostic>,
}

/// Compiles a checked `script`; `file` only names it in diagnostics.
///
/// # Errors
///
/// Returns every construct the VM cannot run yet, in source order within each pass.
pub fn compile(file: &str, script: &Script) -> Result<Program, Vec<Diagnostic>> {
    let mut compiler = Compiler::new(file, script.kind);
    for binding in &script.state {
        compiler.let_stmt(binding);
    }
    let init = compiler.take_chunk();
    let hooks: Vec<Hook> = script
        .handlers
        .iter()
        .map(|handler| compiler.hook(handler))
        .collect();
    if !compiler.diagnostics.is_empty() {
        return Err(compiler.diagnostics);
    }
    Ok(Program {
        file: file.to_string(),
        name: script.name.clone(),
        kind: script.kind,
        state_count: compiler.state_count,
        init,
        hooks,
        outputs: host::outputs(script.kind),
    })
}

impl Compiler {
    fn new(file: &str, kind: ScriptKind) -> Self {
        Self {
            file: file.to_string(),
            kind,
            scopes: vec![HashMap::new()],
            code: Vec::new(),
            locals: 0,
            state_count: 0,
            diagnostics: Vec::new(),
        }
    }

    /// Compiles one `on` block in its own scope; the `ctx` of a tick is a host handle.
    fn hook(&mut self, handler: &Handler) -> Hook {
        self.scopes.push(HashMap::new());
        let event = match &handler.kind {
            HandlerKind::Spawn => Event::Spawn,
            HandlerKind::Tick(ctx) => {
                self.declare(&ctx.text, Binding::Handle(HostRecv::Context));
                Event::Tick
            }
        };
        self.block(&handler.body);
        self.scopes.pop();
        Hook {
            event,
            chunk: self.take_chunk(),
        }
    }

    /// Takes the chunk built so far and starts the next one with no slots.
    fn take_chunk(&mut self) -> Chunk {
        Chunk {
            code: std::mem::take(&mut self.code),
            locals: std::mem::replace(&mut self.locals, 0),
        }
    }

    /// Appends an instruction and returns its index.
    fn emit(&mut self, op: Op, span: Span) -> usize {
        self.code.push(Instr::new(op, span));
        self.code.len() - 1
    }

    /// The index the next instruction will get.
    fn here(&self) -> usize {
        self.code.len()
    }

    /// Sets the jump target of the jump at `at`.
    fn patch(&mut self, at: usize, target: usize) {
        if let Op::Jump(to) | Op::JumpIfFalse(to) | Op::ShortAnd(to) | Op::ShortOr(to) =
            &mut self.code[at].op
        {
            *to = target;
        }
    }

    /// Finds a name, the innermost scope first.
    fn lookup(&self, name: &str) -> Option<Binding> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }

    /// Declares a name in the innermost scope.
    fn declare(&mut self, name: &str, binding: Binding) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), binding);
        }
    }

    /// Records a diagnostic for a construct the VM cannot compile.
    fn error(&mut self, span: Span, code: ErrorCode, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic {
            file: self.file.clone(),
            line: span.line,
            column: span.column,
            severity: Severity::Error,
            code,
            message: message.into(),
        });
    }

    /// Reports a host item the VM does not run yet.
    fn unsupported(&mut self, span: Span, what: &str) {
        let message = format!("`{what}` is not in the VM host surface yet (OPTS-246)");
        self.error(span, ErrorCode::Unsupported, message);
    }
}
