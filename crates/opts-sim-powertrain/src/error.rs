//! Errors of invalid drive data.

use thiserror::Error;

/// Why a [`crate::DriveSpec`] cannot be used.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum SpecError {
    /// A value has to be finite and greater than zero.
    #[error("{field} must be finite and greater than zero, got {value}")]
    NotPositive {
        /// Name of the value.
        field: &'static str,
        /// The value found.
        value: f64,
    },
    /// A value has to be finite and inside a closed range.
    #[error("{field} must be between {min} and {max}, got {value}")]
    OutOfRange {
        /// Name of the value.
        field: &'static str,
        /// Lowest allowed value.
        min: f64,
        /// Highest allowed value.
        max: f64,
        /// The value found.
        value: f64,
    },
    /// The lower end of a range is not below its upper end.
    #[error("{field}: the minimum must be below the maximum")]
    EmptyRange {
        /// Name of the range.
        field: &'static str,
    },
    /// The cell table does not run from charge 0 to 1 in rising order with voltages that never fall.
    #[error(
        "cell table: charge must rise from 0 to 1 and the voltage must be positive and never fall"
    )]
    CellTable,
}

/// Checks that `value` is finite and greater than zero.
pub(crate) fn positive(field: &'static str, value: f64) -> Result<(), SpecError> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(SpecError::NotPositive { field, value })
    }
}

/// Checks that `value` lies in `min..=max`.
pub(crate) fn within(field: &'static str, value: f64, min: f64, max: f64) -> Result<(), SpecError> {
    if value.is_finite() && (min..=max).contains(&value) {
        Ok(())
    } else {
        Err(SpecError::OutOfRange {
            field,
            min,
            max,
            value,
        })
    }
}
