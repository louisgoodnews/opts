//! Operators on values: arithmetic with the checks of the checker's rules, and comparisons.
//!
//! Integer results are checked for overflow. Dividing by zero is a fault for `int` and `float`
//! alike. An `int` and a `float` never meet here: decision 0076 makes that a fault. A pair the checker rejects cannot reach this module; if one does, the result is an
//! `Internal` fault rather than a guess.

use std::cmp::Ordering;

use super::fault::FaultKind;
use super::value::Value;
use crate::{BinaryOp, UnaryOp};

/// The value of `op operand`.
///
/// # Errors
///
/// Returns [`FaultKind::Overflow`] when an `int` negation leaves the `int` range.
pub fn unary(op: UnaryOp, operand: Value) -> Result<Value, FaultKind> {
    match (op, operand) {
        (UnaryOp::Not, Value::Bool(value)) => Ok(Value::Bool(!value)),
        (UnaryOp::Negate, Value::Int(value)) => value
            .checked_neg()
            .map(Value::Int)
            .ok_or(FaultKind::Overflow),
        (UnaryOp::Negate, Value::Float(value)) => Ok(Value::Float(-value)),
        (UnaryOp::Negate, Value::Quantity(value, unit)) => Ok(Value::Quantity(-value, unit)),
        _ => Err(FaultKind::Internal("unary operand")),
    }
}

/// The value of `left op right`. `and` and `or` are compiled as jumps and never reach here.
///
/// # Errors
///
/// Returns a fault for division by zero, integer overflow, an `int` met by a `float`, or an
/// operand pair the checker rejects.
pub fn binary(op: BinaryOp, left: &Value, right: &Value) -> Result<Value, FaultKind> {
    if matches!(
        (left, right),
        (Value::Int(_), Value::Float(_)) | (Value::Float(_), Value::Int(_))
    ) {
        return Err(FaultKind::MixedNumbers);
    }
    match op {
        BinaryOp::Equal => Ok(Value::Bool(equal(left, right))),
        BinaryOp::NotEqual => Ok(Value::Bool(!equal(left, right))),
        BinaryOp::Less => compare(left, right, |o| o == Ordering::Less),
        BinaryOp::LessEqual => compare(left, right, |o| o != Ordering::Greater),
        BinaryOp::Greater => compare(left, right, |o| o == Ordering::Greater),
        BinaryOp::GreaterEqual => compare(left, right, |o| o != Ordering::Less),
        _ => arithmetic(op, left, right),
    }
}

/// Compares two values; `holds` picks the answer from the ordering.
fn compare(
    left: &Value,
    right: &Value,
    holds: impl Fn(Ordering) -> bool,
) -> Result<Value, FaultKind> {
    match ordering(left, right) {
        Some(order) => Ok(Value::Bool(holds(order))),
        None => Ok(Value::Bool(false)),
    }
}

/// Whether two values are equal under the checker's rules.
fn equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Str(a), Value::Str(b)) => a == b,
        _ => ordering(left, right) == Some(Ordering::Equal),
    }
}

/// The ordering of two numbers or two quantities of one unit; `None` for other pairs and NaN.
fn ordering(left: &Value, right: &Value) -> Option<Ordering> {
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => Some(a.cmp(b)),
        (Value::Quantity(a, u), Value::Quantity(b, v)) if u == v => a.partial_cmp(b),
        _ => number(left).ok()?.partial_cmp(&number(right).ok()?),
    }
}

/// The arithmetic operators, for every pair the checker accepts.
fn arithmetic(op: BinaryOp, left: &Value, right: &Value) -> Result<Value, FaultKind> {
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => int_op(op, *a, *b),
        (Value::Quantity(a, u), Value::Quantity(b, v)) if u == v => quantity_pair(op, *a, *b, *u),
        (Value::Quantity(a, unit), other) => quantity_number(op, *a, *unit, number(other)?),
        (other, Value::Quantity(b, unit)) if op == BinaryOp::Multiply => {
            quantity_number(op, *b, *unit, number(other)?)
        }
        _ => float_op(op, number(left)?, number(right)?),
    }
}

/// `int` with `int`: checked, and `/` and `%` refuse a zero divisor.
fn int_op(op: BinaryOp, a: i64, b: i64) -> Result<Value, FaultKind> {
    let result = match op {
        BinaryOp::Add => a.checked_add(b),
        BinaryOp::Subtract => a.checked_sub(b),
        BinaryOp::Multiply => a.checked_mul(b),
        BinaryOp::Divide | BinaryOp::Remainder if b == 0 => return Err(FaultKind::DivideByZero),
        BinaryOp::Divide => a.checked_div(b),
        BinaryOp::Remainder => a.checked_rem(b),
        _ => return Err(FaultKind::Internal("integer operator")),
    };
    result.map(Value::Int).ok_or(FaultKind::Overflow)
}

/// Any other pair of numbers: the result is `float`.
fn float_op(op: BinaryOp, a: f64, b: f64) -> Result<Value, FaultKind> {
    match op {
        BinaryOp::Add => Ok(Value::Float(a + b)),
        BinaryOp::Subtract => Ok(Value::Float(a - b)),
        BinaryOp::Multiply => Ok(Value::Float(a * b)),
        BinaryOp::Divide if b == 0.0 => Err(FaultKind::DivideByZero),
        BinaryOp::Divide => Ok(Value::Float(a / b)),
        _ => Err(FaultKind::Internal("float operator")),
    }
}

/// Two quantities of one unit: they add and subtract; their quotient is a `float`.
fn quantity_pair(op: BinaryOp, a: f64, b: f64, unit: crate::Unit) -> Result<Value, FaultKind> {
    match op {
        BinaryOp::Add => Ok(Value::Quantity(a + b, unit)),
        BinaryOp::Subtract => Ok(Value::Quantity(a - b, unit)),
        BinaryOp::Divide if b == 0.0 => Err(FaultKind::DivideByZero),
        BinaryOp::Divide => Ok(Value::Float(a / b)),
        _ => Err(FaultKind::Internal("quantity operator")),
    }
}

/// A quantity scaled by a number: the unit stays.
fn quantity_number(
    op: BinaryOp,
    value: f64,
    unit: crate::Unit,
    factor: f64,
) -> Result<Value, FaultKind> {
    match op {
        BinaryOp::Multiply => Ok(Value::Quantity(value * factor, unit)),
        BinaryOp::Divide if factor == 0.0 => Err(FaultKind::DivideByZero),
        BinaryOp::Divide => Ok(Value::Quantity(value / factor, unit)),
        _ => Err(FaultKind::Internal("quantity and number operator")),
    }
}

/// The number in an `int` or `float` value.
fn number(value: &Value) -> Result<f64, FaultKind> {
    match value {
        Value::Int(number) => Ok(*number as f64),
        Value::Float(number) => Ok(*number),
        _ => Err(FaultKind::Internal("number operand")),
    }
}
