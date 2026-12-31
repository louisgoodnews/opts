//! Operators: the result type of each unary and binary operator.
//!
//! Rules: `int` and `float` do not mix (decision 0076); both operands of a numeric operator
//! or comparison must have the same type. A quantity adds and subtracts only with the same unit,
//! and scales by a number. Dividing a quantity by a quantity of the same unit gives a `float`.

use super::ty::Ty;
use super::Checker;
use crate::{BinaryOp, ErrorCode, Expr, Span, UnaryOp};

impl Checker {
    /// The type of `op operand`.
    pub(super) fn unary(&mut self, op: UnaryOp, operand: &Expr, span: Span) -> Ty {
        let ty = self.expr(operand);
        let result = match (op, ty) {
            (_, Ty::Unknown) => Some(Ty::Unknown),
            (UnaryOp::Not, Ty::Bool) => Some(Ty::Bool),
            (UnaryOp::Negate, Ty::Int | Ty::Float) => Some(ty),
            (UnaryOp::Negate, Ty::Quantity(_)) => Some(ty),
            _ => None,
        };
        result.unwrap_or_else(|| {
            let symbol = if op == UnaryOp::Not { "not" } else { "-" };
            let message = format!("`{symbol}` cannot be applied to {}", ty.describe());
            self.error(span, ErrorCode::TypeMismatch, message);
            Ty::Unknown
        })
    }

    /// The type of `left op right`.
    pub(super) fn binary(&mut self, op: BinaryOp, left: &Expr, right: &Expr, span: Span) -> Ty {
        let (a, b) = (self.expr(left), self.expr(right));
        let result = if a == Ty::Unknown || b == Ty::Unknown {
            unknown_operand_type(op)
        } else {
            binary_type(op, a, b)
        };
        result.unwrap_or_else(|| {
            let message = format!(
                "`{}` cannot combine {} and {}",
                symbol(op),
                a.describe(),
                b.describe()
            );
            self.error(span, ErrorCode::TypeMismatch, message);
            Ty::Unknown
        })
    }
}

/// The result when one operand is not checked: booleans and comparisons still give a `bool`.
fn unknown_operand_type(op: BinaryOp) -> Option<Ty> {
    match op {
        BinaryOp::And
        | BinaryOp::Or
        | BinaryOp::Equal
        | BinaryOp::NotEqual
        | BinaryOp::Less
        | BinaryOp::LessEqual
        | BinaryOp::Greater
        | BinaryOp::GreaterEqual => Some(Ty::Bool),
        _ => Some(Ty::Unknown),
    }
}

/// The result type for two checked operands, or `None` when the pair is not allowed.
fn binary_type(op: BinaryOp, a: Ty, b: Ty) -> Option<Ty> {
    match op {
        BinaryOp::And | BinaryOp::Or => (a == Ty::Bool && b == Ty::Bool).then_some(Ty::Bool),
        BinaryOp::Equal | BinaryOp::NotEqual => (a.accepts(b) || b.accepts(a)).then_some(Ty::Bool),
        BinaryOp::Less | BinaryOp::LessEqual | BinaryOp::Greater | BinaryOp::GreaterEqual => {
            (same_number(a, b) || same_quantity(a, b)).then_some(Ty::Bool)
        }
        BinaryOp::Add | BinaryOp::Subtract => same_quantity(a, b)
            .then_some(a)
            .or_else(|| number_result(a, b)),
        BinaryOp::Multiply => match (a, b) {
            (Ty::Quantity(_), n) if n.is_numeric() => Some(a),
            (n, Ty::Quantity(_)) if n.is_numeric() => Some(b),
            _ => number_result(a, b),
        },
        BinaryOp::Divide => match (a, b) {
            (Ty::Quantity(_), n) if n.is_numeric() => Some(a),
            _ if same_quantity(a, b) => Some(Ty::Float),
            _ => number_result(a, b),
        },
        BinaryOp::Remainder => (a == Ty::Int && b == Ty::Int).then_some(Ty::Int),
    }
}

fn same_number(a: Ty, b: Ty) -> bool {
    matches!((a, b), (Ty::Int, Ty::Int) | (Ty::Float, Ty::Float))
}

fn same_quantity(a: Ty, b: Ty) -> bool {
    matches!((a, b), (Ty::Quantity(x), Ty::Quantity(y)) if x == y)
}

/// `int` with `int` gives `int`; `float` with `float` gives `float`; no mixing (decision 0076).
fn number_result(a: Ty, b: Ty) -> Option<Ty> {
    match (a, b) {
        (Ty::Int, Ty::Int) => Some(Ty::Int),
        (Ty::Float, Ty::Float) => Some(Ty::Float),
        _ => None,
    }
}

fn symbol(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Or => "or",
        BinaryOp::And => "and",
        BinaryOp::Equal => "==",
        BinaryOp::NotEqual => "!=",
        BinaryOp::Less => "<",
        BinaryOp::LessEqual => "<=",
        BinaryOp::Greater => ">",
        BinaryOp::GreaterEqual => ">=",
        BinaryOp::Add => "+",
        BinaryOp::Subtract => "-",
        BinaryOp::Multiply => "*",
        BinaryOp::Divide => "/",
        BinaryOp::Remainder => "%",
    }
}
