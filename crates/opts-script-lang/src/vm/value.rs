//! Values the VM computes with, and the text `print` shows for them.

use super::fault::FaultKind;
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

/// Writes `value` into a variable. A variable holds a float exactly when it was declared `float`,
/// so an `int` written over a float is a fault (decision 0076: no implicit conversion); the old
/// value stays. The checker should have rejected such a script before it ran.
///
/// # Errors
///
/// Returns [`FaultKind::MixedNumbers`] for an `int` written into a `float` variable.
pub fn store(slot: &mut Value, value: Value) -> Result<(), FaultKind> {
    if matches!((&*slot, &value), (Value::Float(_), Value::Int(_))) {
        return Err(FaultKind::MixedNumbers);
    }
    *slot = value;
    Ok(())
}

/// The symbol that writes a unit in messages, such as `kmh`.
fn unit_symbol(unit: Unit) -> &'static str {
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
