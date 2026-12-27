//! Statements: bindings, assignments, `if`, `while` and the host `print`.

use std::collections::HashMap;

use super::super::code::Op;
use super::host::{self, HostRecv};
use super::{Binding, Compiler};
use crate::{ErrorCode, Expr, ExprKind, Let, Stmt, StmtKind};

impl Compiler {
    /// Compiles a statements block in a new scope.
    pub(super) fn block(&mut self, statements: &[Stmt]) {
        self.scopes.push(HashMap::new());
        for statement in statements {
            self.statement(statement);
        }
        self.scopes.pop();
    }

    fn statement(&mut self, statement: &Stmt) {
        match &statement.kind {
            StmtKind::Let(binding) => self.let_stmt(binding),
            StmtKind::Assign { target, value } => self.assign(target, value),
            StmtKind::If {
                condition,
                then,
                otherwise,
            } => self.if_stmt(condition, then, otherwise, statement.span),
            StmtKind::While { condition, body } => self.while_stmt(condition, body, statement.span),
            StmtKind::Call(call) => self.call_stmt(call),
        }
    }

    /// Compiles `let name: Type = value`. A value that is a host object only renames it. In the
    /// state scope the value goes to a state slot, elsewhere to a frame slot.
    pub(super) fn let_stmt(&mut self, binding: &Let) {
        if let Some(recv) = self.handle_of(&binding.value) {
            self.declare(&binding.name.text, Binding::Handle(recv));
            return;
        }
        self.expr(&binding.value);
        let span = binding.value.span;
        if binding.ty.as_ref().is_some_and(|ty| ty.text == "float") {
            self.emit(Op::ExpectFloat, span);
        }
        let slot = if self.scopes.len() == 1 {
            self.state_count += 1;
            self.emit(Op::StoreState(self.state_count - 1), span);
            Binding::State(self.state_count - 1)
        } else {
            self.locals += 1;
            self.emit(Op::StoreLocal(self.locals - 1), span);
            Binding::Local(self.locals - 1)
        };
        self.declare(&binding.name.text, slot);
    }

    /// Compiles `target = value`: a name stores a variable, `self.lit` buffers the output.
    fn assign(&mut self, target: &Expr, value: &Expr) {
        self.expr(value);
        match &target.kind {
            ExprKind::Name(name) => match self.lookup(name) {
                Some(Binding::Local(slot)) => {
                    self.emit(Op::StoreLocal(slot), target.span);
                }
                Some(Binding::State(slot)) => {
                    self.emit(Op::StoreState(slot), target.span);
                }
                _ => self.unsupported(target.span, name),
            },
            ExprKind::Field { base, name } => match self.handle_of(base) {
                Some(recv) if host::writes_lit(self.kind, recv, &name.text) => {
                    self.emit(Op::SetLit, target.span);
                }
                _ => self.unsupported(target.span, &name.text),
            },
            _ => self.error(
                target.span,
                ErrorCode::InvalidAssignTarget,
                "only a name or a field can be assigned",
            ),
        }
    }

    fn if_stmt(&mut self, condition: &Expr, then: &[Stmt], otherwise: &[Stmt], span: crate::Span) {
        self.expr(condition);
        let skip = self.emit(Op::JumpIfFalse(0), span);
        self.block(then);
        if otherwise.is_empty() {
            let end = self.here();
            self.patch(skip, end);
            return;
        }
        let leave = self.emit(Op::Jump(0), span);
        let else_start = self.here();
        self.patch(skip, else_start);
        self.block(otherwise);
        let end = self.here();
        self.patch(leave, end);
    }

    fn while_stmt(&mut self, condition: &Expr, body: &[Stmt], span: crate::Span) {
        let start = self.here();
        self.expr(condition);
        let exit = self.emit(Op::JumpIfFalse(0), span);
        self.block(body);
        self.emit(Op::Jump(start), span);
        let end = self.here();
        self.patch(exit, end);
    }

    /// Compiles a statement that is a call. Only `print` runs in this slice.
    fn call_stmt(&mut self, call: &Expr) {
        let ExprKind::Call { callee, arguments } = &call.kind else {
            self.error(call.span, ErrorCode::NoEffect, "this has no effect");
            return;
        };
        match (&callee.kind, arguments.as_slice()) {
            (ExprKind::Name(name), [argument]) if name == "print" => {
                self.expr(argument);
                self.emit(Op::Print, call.span);
            }
            (ExprKind::Name(name), _) => self.unsupported(call.span, name),
            (ExprKind::Field { name, .. }, _) => self.unsupported(call.span, &name.text),
            _ => self.unsupported(call.span, "call"),
        }
    }

    /// The host object a name or `self` stands for, if the expression is one.
    pub(super) fn handle_of(&self, expr: &Expr) -> Option<HostRecv> {
        let ExprKind::Name(name) = &expr.kind else {
            return None;
        };
        match self.lookup(name) {
            Some(Binding::Handle(recv)) => Some(recv),
            None if name == "self" => Some(HostRecv::SelfRef),
            _ => None,
        }
    }
}
