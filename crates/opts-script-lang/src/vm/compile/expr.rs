//! Expressions: literals, names, host fields, operators with short-circuit `and` and `or`.

use super::super::code::{HostField, Op};
use super::super::value::Value;
use super::host;
use super::{Binding, Compiler};
use crate::{BinaryOp, ErrorCode, Expr, ExprKind, Ident, Span};

impl Compiler {
    /// Compiles `expr` so that its value is left on the stack.
    pub(super) fn expr(&mut self, expr: &Expr) {
        let span = expr.span;
        match &expr.kind {
            ExprKind::Int(value) => self.push(Value::Int(*value), span),
            ExprKind::Float(value) => self.push(Value::Float(*value), span),
            ExprKind::Bool(value) => self.push(Value::Bool(*value), span),
            ExprKind::Str(text) => self.push(Value::Str(text.clone()), span),
            ExprKind::Quantity { value, unit } => {
                let number = literal_number(value);
                self.push(Value::Quantity(number, *unit), span);
            }
            ExprKind::Name(name) => self.name(name, span),
            ExprKind::Field { base, name } => self.field(base, name, span),
            ExprKind::Call { .. } => self.error(
                span,
                ErrorCode::Unsupported,
                "a call with a value is not in the VM yet",
            ),
            ExprKind::Unary { op, operand } => {
                self.expr(operand);
                self.emit(Op::Unary(*op), span);
            }
            ExprKind::Binary {
                op: BinaryOp::And,
                left,
                right,
            } => self.short_circuit(left, right, true, span),
            ExprKind::Binary {
                op: BinaryOp::Or,
                left,
                right,
            } => self.short_circuit(left, right, false, span),
            ExprKind::Binary { op, left, right } => {
                self.expr(left);
                self.expr(right);
                self.emit(Op::Binary(*op), span);
            }
        }
    }

    fn push(&mut self, value: Value, span: Span) {
        self.emit(Op::Push(value), span);
    }

    /// Compiles `left and right` (or `or`): the right side runs only when the left does not
    /// decide the result, so a fault in the right side is not reached in that case.
    fn short_circuit(&mut self, left: &Expr, right: &Expr, and: bool, span: Span) {
        self.expr(left);
        let op = if and {
            Op::ShortAnd(0)
        } else {
            Op::ShortOr(0)
        };
        let at = self.emit(op, span);
        self.expr(right);
        let end = self.here();
        self.patch(at, end);
    }

    fn name(&mut self, name: &str, span: Span) {
        match self.lookup(name) {
            Some(Binding::Local(slot)) => {
                self.emit(Op::LoadLocal(slot), span);
            }
            Some(Binding::State(slot)) => {
                self.emit(Op::LoadState(slot), span);
            }
            Some(Binding::Handle(_)) => self.error(
                span,
                ErrorCode::TypeMismatch,
                format!("`{name}` is a host object, not a value"),
            ),
            None => self.unsupported(span, name),
        }
    }

    fn field(&mut self, base: &Expr, name: &Ident, span: Span) {
        let field: Option<HostField> = self
            .handle_of(base)
            .and_then(|recv| host::read(self.kind, recv, &name.text));
        match field {
            Some(field) => {
                self.emit(Op::Host(field), span);
            }
            None => self.unsupported(span, &name.text),
        }
    }
}

/// The number written before a unit. The checker allows only `int` and `float` here.
fn literal_number(expr: &Expr) -> f64 {
    match expr.kind {
        ExprKind::Int(value) => value as f64,
        ExprKind::Float(value) => value,
        _ => 0.0,
    }
}
