//! Expressions of the syntax tree.

use crate::{Ident, Span};

/// A unit written after a number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Kilometres per hour.
    Kmh,
    /// Metres.
    Metre,
    /// Seconds.
    Second,
    /// Euros.
    Euro,
    /// Bar (pressure).
    Bar,
    /// Kilopascals (pressure).
    Kpa,
    /// Kilowatts (power).
    Kw,
    /// Kilonewtons (force).
    Kn,
    /// Metric tonnes (mass).
    Tonne,
    /// Degrees (angle).
    Deg,
    /// Radians (angle).
    Rad,
    /// Kelvin (temperature).
    Kelvin,
    /// Hertz (frequency).
    Hz,
    /// Decibels (sound level / gain).
    Db,
}

impl Unit {
    /// The unit spelled `word`, if it is one.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        match word {
            "kmh" => Some(Self::Kmh),
            "m" => Some(Self::Metre),
            "s" => Some(Self::Second),
            "EUR" => Some(Self::Euro),
            "bar" => Some(Self::Bar),
            "kPa" => Some(Self::Kpa),
            "kW" => Some(Self::Kw),
            "kN" => Some(Self::Kn),
            "t" => Some(Self::Tonne),
            "deg" => Some(Self::Deg),
            "rad" => Some(Self::Rad),
            "K" => Some(Self::Kelvin),
            "Hz" => Some(Self::Hz),
            "dB" => Some(Self::Db),
            _ => None,
        }
    }
}

/// An operator with one operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    /// `-`
    Negate,
    /// `not`
    Not,
}

/// An operator with two operands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    /// `or`
    Or,
    /// `and`
    And,
    /// `==`
    Equal,
    /// `!=`
    NotEqual,
    /// `<`
    Less,
    /// `<=`
    LessEqual,
    /// `>`
    Greater,
    /// `>=`
    GreaterEqual,
    /// `+`
    Add,
    /// `-`
    Subtract,
    /// `*`
    Multiply,
    /// `/`
    Divide,
    /// `%`
    Remainder,
}

/// One expression.
#[derive(Debug, Clone, PartialEq)]
pub struct Expr {
    /// What it computes.
    pub kind: ExprKind,
    /// Where it starts.
    pub span: Span,
}

/// What an expression computes.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprKind {
    /// A whole number.
    Int(i64),
    /// A decimal number.
    Float(f64),
    /// `true` or `false`.
    Bool(bool),
    /// A string literal.
    Str(String),
    /// A number with a unit; `value` is an `Int` or a `Float`.
    Quantity {
        /// The number.
        value: Box<Expr>,
        /// The unit.
        unit: Unit,
    },
    /// A variable, `self` or the context.
    Name(String),
    /// `base.name`
    Field {
        /// The value read from.
        base: Box<Expr>,
        /// The field.
        name: Ident,
    },
    /// `callee(arguments)`
    Call {
        /// The function: a name or a field.
        callee: Box<Expr>,
        /// The arguments in order.
        arguments: Vec<Expr>,
    },
    /// An operator with one operand.
    Unary {
        /// The operator.
        op: UnaryOp,
        /// The operand.
        operand: Box<Expr>,
    },
    /// An operator with two operands.
    Binary {
        /// The operator.
        op: BinaryOp,
        /// The left operand.
        left: Box<Expr>,
        /// The right operand.
        right: Box<Expr>,
    },
}
