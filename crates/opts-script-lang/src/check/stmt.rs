//! Statements and handlers: bindings with inference, assignments to declared outputs,
//! conditions, loops and the handler scopes.

use std::collections::HashMap;

use super::host::{kind_word, Sig};
use super::ty::{Recv, Ty};
use super::Checker;
use crate::{ErrorCode, Expr, ExprKind, Handler, HandlerKind, Let, Stmt, StmtKind};

impl Checker {
    /// Checks `let name: Type = value`. Without an annotation the type is inferred from the value.
    pub(super) fn binding(&mut self, binding: &Let) {
        let mut found = self.expr(&binding.value);
        if found == Ty::Nothing {
            let message = "this call returns nothing, so it has no value to bind";
            self.error(binding.value.span, ErrorCode::TypeMismatch, message);
            found = Ty::Unknown;
        }
        let ty = match &binding.ty {
            Some(written) => match Ty::from_name(&written.text) {
                Some(ty) => {
                    self.expect(ty, found, binding.value.span, "the value");
                    ty
                }
                None => {
                    let message = format!("unknown type `{}`", written.text);
                    self.error(written.span, ErrorCode::UnknownType, message);
                    Ty::Unknown
                }
            },
            None => found,
        };
        if !self.declare(&binding.name.text, ty) {
            let message = format!("`{}` is already declared in this block", binding.name.text);
            self.error(binding.name.span, ErrorCode::DuplicateName, message);
        }
    }

    /// Checks one `on` block in its own scope and returns its name, `spawn` or `tick`.
    pub(super) fn handler(&mut self, handler: &Handler) -> String {
        self.scopes.push(HashMap::new());
        let name = match &handler.kind {
            HandlerKind::Spawn => "spawn".to_string(),
            HandlerKind::Tick(ctx) => {
                self.declare(&ctx.text, Ty::Handle(Recv::Context));
                "tick".to_string()
            }
        };
        self.block(&handler.body);
        self.scopes.pop();
        name
    }

    /// Checks the statements of a block in a new scope.
    pub(super) fn block(&mut self, statements: &[Stmt]) {
        self.scopes.push(HashMap::new());
        for statement in statements {
            self.statement(statement);
        }
        self.scopes.pop();
    }

    fn statement(&mut self, statement: &Stmt) {
        match &statement.kind {
            StmtKind::Let(binding) => self.binding(binding),
            StmtKind::Assign { target, value } => self.assign(target, value),
            StmtKind::If {
                condition,
                then,
                otherwise,
            } => {
                self.condition(condition);
                self.block(then);
                self.block(otherwise);
            }
            StmtKind::While { condition, body } => {
                self.condition(condition);
                self.block(body);
            }
            StmtKind::Call(call) => {
                self.expr(call);
            }
        }
    }

    fn condition(&mut self, condition: &Expr) {
        let ty = self.expr(condition);
        self.expect(Ty::Bool, ty, condition.span, "a condition");
    }

    /// Checks `target = value`. A name must be a local or state; a field must be a declared
    /// output of this script's kind.
    fn assign(&mut self, target: &Expr, value: &Expr) {
        let found = self.expr(value);
        match &target.kind {
            ExprKind::Name(name) => match self.lookup(name) {
                Some(Ty::Handle(_)) => {
                    let message = format!("`{name}` cannot be assigned");
                    self.error(target.span, ErrorCode::NotAnOutput, message);
                }
                Some(ty) => self.expect(ty, found, value.span, "the assigned value"),
                None => {
                    let message = format!("unknown name `{name}`");
                    self.error(target.span, ErrorCode::UnknownName, message);
                }
            },
            ExprKind::Field { base, name } => {
                let Some(recv) = self.receiver(base) else {
                    return;
                };
                self.assign_field(recv, name.text.as_str(), name.span, found, value.span);
            }
            _ => {
                let message = "only a name or a field can be assigned";
                self.error(target.span, ErrorCode::InvalidAssignTarget, message);
            }
        }
    }

    /// Checks an assignment to a host field: it must be owned, a declared output, and typed.
    fn assign_field(
        &mut self,
        recv: Recv,
        name: &str,
        span: crate::Span,
        found: Ty,
        value: crate::Span,
    ) {
        match self.host_item(recv, name, span) {
            Some(Sig::Field { ty, writable: true }) => {
                self.expect(ty, found, value, "the assigned value");
                self.outputs.insert(name.to_string());
            }
            Some(_) => {
                let message = format!(
                    "`{name}` is not a declared output of {} scripts",
                    kind_word(self.kind)
                );
                self.error(span, ErrorCode::NotAnOutput, message);
            }
            None => {}
        }
    }
}
