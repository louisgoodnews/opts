//! The syntax tree of one script file.

use crate::{Expr, Span};

/// A name as written.
#[derive(Debug, Clone, PartialEq)]
pub struct Ident {
    /// The text.
    pub text: String,
    /// Where it is.
    pub span: Span,
}

/// The kind of thing a script attaches to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptKind {
    /// A vehicle.
    Vehicle,
    /// A person.
    Person,
    /// A scenery object.
    Object,
}

/// A whole script: its state and its handlers, each in source order.
#[derive(Debug, Clone, PartialEq)]
pub struct Script {
    /// What the script attaches to.
    pub kind: ScriptKind,
    /// The quoted name after the kind.
    pub name: String,
    /// The `let` declarations outside any handler.
    pub state: Vec<Let>,
    /// The `on` blocks.
    pub handlers: Vec<Handler>,
}

/// Which event a handler answers.
#[derive(Debug, Clone, PartialEq)]
pub enum HandlerKind {
    /// `on spawn`
    Spawn,
    /// `on tick(ctx)`, with the name given to the context.
    Tick(Ident),
}

/// An `on` block.
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    /// The event.
    pub kind: HandlerKind,
    /// The statements.
    pub body: Vec<Stmt>,
    /// Where `on` is.
    pub span: Span,
}

/// `let name: Type = value`, the type being optional.
#[derive(Debug, Clone, PartialEq)]
pub struct Let {
    /// The new name.
    pub name: Ident,
    /// The written type, if any.
    pub ty: Option<Ident>,
    /// The first value.
    pub value: Expr,
}

/// One statement.
#[derive(Debug, Clone, PartialEq)]
pub struct Stmt {
    /// What it does.
    pub kind: StmtKind,
    /// Where it starts.
    pub span: Span,
}

/// What a statement does.
#[derive(Debug, Clone, PartialEq)]
pub enum StmtKind {
    /// A local variable.
    Let(Let),
    /// `target = value`; the target is a name or a field.
    Assign {
        /// What is written.
        target: Expr,
        /// The new value.
        value: Expr,
    },
    /// `if condition { .. } else { .. }`; `else if` is an `else` holding one `If`.
    If {
        /// The test.
        condition: Expr,
        /// Run when the test is true.
        then: Vec<Stmt>,
        /// Run otherwise; empty without `else`.
        otherwise: Vec<Stmt>,
    },
    /// `while condition { .. }`
    While {
        /// The test.
        condition: Expr,
        /// The loop body.
        body: Vec<Stmt>,
    },
    /// A function or method call.
    Call(Expr),
}
