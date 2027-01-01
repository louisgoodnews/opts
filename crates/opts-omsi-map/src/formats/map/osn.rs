//! The scenario state file of a map (`laststn.osn`): only its `[time]` block is read.
//!
//! The file is the state OMSI saved when the map author last left the map (vehicles, signals,
//! weather link, the clock). Its `[time]` block is the one place a map carries a time of day;
//! `global.cfg` has none. See `docs/src/formats/map/global-cfg.md` (*laststn.osn*).

use crate::formats::text::decode_bytes;

/// The clock of the saved map state, from the five lines after `[time]`: year, day of the year,
/// hour, minute and (fractional) seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OsnTime {
    /// Year (1988 to 2028 in the installed maps).
    pub year: i32,
    /// Day of the year, 1 to 366.
    pub day_of_year: u32,
    /// Hour, 0 to 23.
    pub hour: u32,
    /// Minute, 0 to 59.
    pub minute: u32,
    /// Seconds into the minute.
    pub second: f64,
}

/// How many leading bytes of a `laststn.osn` hold the `[time]` block: in the installed maps it
/// starts within the first 364 bytes of a file of up to 285 KB, so a reader can stop here.
pub const OSN_TIME_PREFIX_BYTES: usize = 4096;

impl OsnTime {
    /// Reads the `[time]` block of a (possibly truncated) `laststn.osn`; `None` when there is no
    /// block or a value is not a number inside its range.
    #[must_use]
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        let text = decode_bytes(bytes);
        let mut lines = text.lines().map(str::trim);
        lines.find(|l| l.eq_ignore_ascii_case("[time]"))?;
        let mut number = || -> Option<f64> {
            let value: f64 = lines.next()?.replace(',', ".").parse().ok()?;
            value.is_finite().then_some(value)
        };
        let (year, day, hour, minute) = (number()?, number()?, number()?, number()?);
        let second = number().unwrap_or(0.0);
        let whole = |v: f64, lo: f64, hi: f64| (lo..=hi).contains(&v.trunc()).then_some(v as i64);
        Some(Self {
            year: i32::try_from(whole(year, 1.0, 9999.0)?).ok()?,
            day_of_year: u32::try_from(whole(day, 1.0, 366.0)?).ok()?,
            hour: u32::try_from(whole(hour, 0.0, 23.0)?).ok()?,
            minute: u32::try_from(whole(minute, 0.0, 59.0)?).ok()?,
            second: second.clamp(0.0, 59.999),
        })
    }

    /// The time of day as `(hour, minute)`.
    #[must_use]
    pub fn clock(&self) -> (u32, u32) {
        (self.hour, self.minute)
    }
}

#[cfg(test)]
#[path = "osn/tests/unit.rs"]
mod tests;
