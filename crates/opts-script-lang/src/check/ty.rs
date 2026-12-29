//! Types of the checker: what a name or an expression holds.

use crate::Unit;

/// Which host object a field or method belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recv {
    /// A name with no receiver, such as `print`.
    Global,
    /// The script's own object, `self`.
    SelfRef,
    /// The world handle, `world`.
    World,
    /// The context a `tick` handler receives, such as `ctx`.
    Context,
}

/// A type. `Unknown` marks a value whose type is not checked: an error was already reported for
/// it, or the host does not type it yet. It is accepted wherever a type is expected.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ty {
    /// A whole number.
    Int,
    /// A decimal number.
    Float,
    /// `true` or `false`.
    Bool,
    /// A string.
    Str,
    /// A number with a unit, such as `kmh`.
    Quantity(Unit),
    /// A host object, named by its receiver.
    Handle(Recv),
    /// No value, as returned by a function used for its effect.
    Nothing,
    /// A value whose type is not checked.
    Unknown,
}

impl Ty {
    /// The type named by a `let` annotation, if the language has one with that name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "int" => Some(Self::Int),
            "float" => Some(Self::Float),
            "bool" => Some(Self::Bool),
            "string" => Some(Self::Str),
            other => Unit::from_word(other).map(Self::Quantity),
        }
    }

    /// Whether a value of type `found` may be used where `self` is expected. The only
    /// conversion is `int` to `float`; there is no other implicit conversion.
    #[must_use]
    pub fn accepts(self, found: Self) -> bool {
        match (self, found) {
            (Self::Unknown, _) | (_, Self::Unknown) | (Self::Float, Self::Int) => true,
            (expected, actual) => expected == actual,
        }
    }

    /// Whether the type is `int` or `float`.
    #[must_use]
    pub fn is_numeric(self) -> bool {
        matches!(self, Self::Int | Self::Float)
    }

    /// The type as written in messages.
    #[must_use]
    pub fn describe(self) -> String {
        match self {
            Self::Int => "int".to_string(),
            Self::Float => "float".to_string(),
            Self::Bool => "bool".to_string(),
            Self::Str => "string".to_string(),
            Self::Quantity(unit) => unit_word(unit).to_string(),
            Self::Handle(_) => "a host object".to_string(),
            Self::Nothing => "nothing".to_string(),
            Self::Unknown => "a value of unknown type".to_string(),
        }
    }
}

/// The word that writes a unit in source, such as `kmh`.
#[must_use]
pub fn unit_word(unit: Unit) -> &'static str {
    match unit {
        Unit::Kmh => "kmh",
        Unit::Metre => "m",
        Unit::Second => "s",
        Unit::Euro => "EUR",
        Unit::Bar => "bar",
        Unit::Kpa => "kPa",
        Unit::Kw => "kW",
        Unit::Kn => "kN",
        Unit::Tonne => "t",
        Unit::Deg => "deg",
        Unit::Rad => "rad",
        Unit::Kelvin => "K",
        Unit::Hz => "Hz",
        Unit::Db => "dB",
    }
}
