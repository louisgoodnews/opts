//! The shapes of the typed keywords: each parses one block's values into its typed field.

use crate::error::OcuError;
use crate::model::{Date, NumberTour, OcuBlock, TypeTour, TypesPreferred, ValidRange};

/// `[valid]`: exactly two `yyyymmdd` dates.
pub(crate) fn valid_range(block: &OcuBlock) -> Result<ValidRange, OcuError> {
    match block.values.as_slice() {
        [first, last] => Ok(ValidRange {
            first: date(block, first)?,
            last: date(block, last)?,
        }),
        _ => Err(bad(block, "expected two dates")),
    }
}

/// One `yyyymmdd` date with the month and day in range.
fn date(block: &OcuBlock, text: &str) -> Result<Date, OcuError> {
    if text.len() != 8 || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad(block, "a date is not eight digits"));
    }
    let year: u16 = text[0..4].parse().map_err(|_| bad(block, "bad year"))?;
    let month: u8 = text[4..6].parse().map_err(|_| bad(block, "bad month"))?;
    let day: u8 = text[6..8].parse().map_err(|_| bad(block, "bad day"))?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(bad(block, "month or day out of range"));
    }
    Ok(Date { year, month, day })
}

/// A block with exactly one non-empty value line.
pub(crate) fn single_value(block: &OcuBlock) -> Result<String, OcuError> {
    match block.values.as_slice() {
        [only] if !only.is_empty() => Ok(only.clone()),
        _ => Err(bad(block, "expected one non-empty line")),
    }
}

/// The rows of `[number_tour]`: `<fleet number><TAB><tour name>`.
pub(crate) fn number_tours(block: &OcuBlock) -> Result<Vec<NumberTour>, OcuError> {
    block
        .values
        .iter()
        .map(|row| {
            let (fleet, tour) = tab_row(block, row)?;
            let fleet = fleet
                .parse::<u32>()
                .map_err(|_| bad(block, "fleet number is not a whole number"))?;
            Ok(NumberTour {
                fleet,
                tour: tour.to_string(),
            })
        })
        .collect()
}

/// The rows of `[type_tour]`: `<text><TAB><tour name>`.
pub(crate) fn type_tours(block: &OcuBlock) -> Result<Vec<TypeTour>, OcuError> {
    block
        .values
        .iter()
        .map(|row| {
            let (kind, tour) = tab_row(block, row)?;
            Ok(TypeTour {
                kind: kind.to_string(),
                tour: tour.to_string(),
            })
        })
        .collect()
}

/// Splits a row at its single tab; both halves must be non-empty.
fn tab_row<'a>(block: &OcuBlock, row: &'a str) -> Result<(&'a str, &'a str), OcuError> {
    match row.split_once('\t') {
        Some((left, right)) if !left.is_empty() && !right.is_empty() && !right.contains('\t') => {
            Ok((left, right))
        }
        _ => Err(bad(block, "a row is not two tab-separated fields")),
    }
}

/// `[types_prefered]`: a decimal factor (digits, a point, digits), then vehicle files.
pub(crate) fn types_preferred(block: &OcuBlock) -> Result<TypesPreferred, OcuError> {
    let (factor_text, vehicles) = block
        .values
        .split_first()
        .ok_or_else(|| bad(block, "no preference factor"))?;
    let decimal_shape = factor_text.split_once('.').is_some_and(|(whole, frac)| {
        !whole.is_empty()
            && !frac.is_empty()
            && whole.bytes().all(|b| b.is_ascii_digit())
            && frac.bytes().all(|b| b.is_ascii_digit())
    });
    if !decimal_shape {
        return Err(bad(block, "the preference factor is not a decimal"));
    }
    let factor: f64 = factor_text
        .parse()
        .map_err(|_| bad(block, "the preference factor is not a decimal"))?;
    Ok(TypesPreferred {
        factor,
        vehicles: vehicles.to_vec(),
    })
}

/// A [`OcuError::BadValue`] for a block.
pub(crate) fn bad(block: &OcuBlock, reason: &'static str) -> OcuError {
    OcuError::BadValue {
        keyword: block.keyword.clone(),
        line: block.line,
        reason,
    }
}
