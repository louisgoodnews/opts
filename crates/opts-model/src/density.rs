//! Day-of-week masks and the unscheduled traffic density curve of a map (M-0177 S6).

/// Day-of-week bits of a density profile: a profile with mask `0` applies every day, otherwise
/// the mask is a sum of these bits.
pub mod day {
    /// Monday to Friday.
    pub const WEEKDAY: u8 = 1;
    /// Saturday.
    pub const SATURDAY: u8 = 2;
    /// Sunday (and public holidays).
    pub const SUNDAY: u8 = 4;
}

/// A piecewise-linear density curve over the hours of a day, for the days in `days`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DensityProfileRecord {
    /// Days the curve applies to (`0` = all, else a sum of the [`day`] bits).
    pub days: u8,
    /// `(hour 0..=24, density)` points in file order.
    pub points: Vec<(f32, f32)>,
}
