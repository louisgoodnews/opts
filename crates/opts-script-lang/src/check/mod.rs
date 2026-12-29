//! The checker: static types with inference, object-kind ownership and declared outputs.
//!
//! [`check`] runs after the parser on one syntax tree. It infers the type of every `let` without
//! an annotation, types each expression, and rejects any host name the script's kind does not
//! own. A script may assign only the fields the host marks as outputs. A script that passes
//! lists its handlers and the outputs it writes; a script that fails returns every diagnostic.
//!
//! Module layout: `ty` (types), `host` (the host catalogue), `expr` (expressions and calls),
//! `ops` (operators), `stmt` (statements and handlers). The rules are in
//! `docs/src/scripting/checker.md`.

mod call;
mod catalogue;
mod expr;
mod host;
mod ops;
mod stmt;
mod ty;

use std::collections::{BTreeSet, HashMap};

use crate::{Diagnostic, ErrorCode, Script, ScriptKind, Severity, Span};
use ty::Ty;

/// What a script checked to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    /// The kind the script attaches to.
    pub kind: ScriptKind,
    /// The quoted name after the kind.
    pub name: String,
    /// The handlers it declares, in source order: `spawn` and `tick`.
    pub handlers: Vec<String>,
    /// The declared outputs it writes, sorted by name.
    pub outputs: Vec<String>,
}

/// Checks `script`; `file` only names it in diagnostics.
///
/// # Errors
///
/// Returns every diagnostic found, in source order within each pass. A script with none is
/// accepted and described by [`Checked`].
pub fn check(file: &str, script: &Script) -> Result<Checked, Vec<Diagnostic>> {
    let mut checker = Checker::new(file, script.kind);
    for binding in &script.state {
        checker.binding(binding);
    }
    let mut handlers: Vec<String> = Vec::new();
    for handler in &script.handlers {
        let name = checker.handler(handler);
        if handlers.contains(&name) {
            checker.error(
                handler.span,
                ErrorCode::DuplicateName,
                format!("the `on {name}` handler is given twice"),
            );
        }
        handlers.push(name);
    }
    if checker.diagnostics.is_empty() {
        Ok(Checked {
            kind: script.kind,
            name: script.name.clone(),
            handlers,
            outputs: checker.outputs.into_iter().collect(),
        })
    } else {
        Err(checker.diagnostics)
    }
}

/// The state of one check: the scopes of names, the outputs written and the diagnostics.
struct Checker {
    file: String,
    kind: ScriptKind,
    /// Index 0 holds the script state; each block and handler pushes a scope.
    scopes: Vec<HashMap<String, Ty>>,
    outputs: BTreeSet<String>,
    diagnostics: Vec<Diagnostic>,
}

impl Checker {
    fn new(file: &str, kind: ScriptKind) -> Self {
        Self {
            file: file.to_string(),
            kind,
            scopes: vec![HashMap::new()],
            outputs: BTreeSet::new(),
            diagnostics: Vec::new(),
        }
    }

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

    /// Finds a local name, the innermost scope first.
    fn lookup(&self, name: &str) -> Option<Ty> {
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name).copied())
    }

    /// Declares a name in the innermost scope; `false` if that scope already has it.
    fn declare(&mut self, name: &str, ty: Ty) -> bool {
        let scope = self.scopes.last_mut().expect("at least the state scope");
        if scope.contains_key(name) {
            return false;
        }
        scope.insert(name.to_string(), ty);
        true
    }

    /// Reports `C001` unless a value of type `found` fits `expected`.
    fn expect(&mut self, expected: Ty, found: Ty, span: Span, what: &str) {
        if !expected.accepts(found) {
            let hint = if expected == Ty::Float && found == Ty::Int {
                " (write a float literal, e.g. 2.0)"
            } else {
                ""
            };
            let message = format!(
                "{what} needs {}, found {}{hint}",
                expected.describe(),
                found.describe()
            );
            self.error(span, ErrorCode::TypeMismatch, message);
        }
    }
}
