//! Values the VM computes with, and the text `print` shows for them.

use crate::Unit;

/// One value on the VM stack or in a variable.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A whole number.
    Int(i64),
    /// A decimal number.
    Float(f64),
    /// `true` or `false`.
    Bool(bool),
    /// A string.
    Str(String),
    /// A number with its unit, such as `50 kmh`.
    Quantity(f64, Unit),
    /// No value yet: a variable before its first store.
    Nothing,
}

impl Value {
    /// The text `print` shows for this value.
    #[must_use]
    pub fn text(&self) -> String {
        match self {
            Self::Int(value) => value.to_string(),
            Self::Float(value) => value.to_string(),
            Self::Bool(value) => value.to_string(),
            Self::Str(value) => value.clone(),
            Self::Quantity(value, unit) => format!("{value} {}", unit_symbol(*unit)),
            Self::Nothing => String::new(),
        }
    }
}

/// Writes `value` into a variable. An `int` stored into a `float` variable is widened, the one
/// implicit conversion the checker allows. A variable holds a float exactly when it was declared
/// `float` (or inferred as one), so its old value tells the kind.
pub fn store(slot: &mut Value, value: Value) {
    let slot_is_float = matches!(slot, Value::Float(_));
    *slot = match value {
        Value::Int(number) if slot_is_float => Value::Float(number as f64),
        other => other,
    };
}

/// The symbol that writes a unit in messages, such as `kmh`.
fn unit_symbol(unit: Unit) -> &'static str {
    match unit {
        Unit::Kmh => "kmh",
        Unit::Metre => "m",
        Unit::Second => "s",
        Unit::Euro => "EUR",
    }
}
