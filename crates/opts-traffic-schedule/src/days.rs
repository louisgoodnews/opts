//! The day types of tours: the days a tour runs on, read from its name (`Mo-Fr 6`, `Sa 4`,
//! `So 2`, `Sa+So 1`). A tour name without a day runs every day of its line file.
//!
//! OMSI's own rule for a tour's days is not known (`docs/src/formats/text/timetable.md`, *Day
//! types*); this is the reading the map's names support. Holidays are not read.

use super::line_runs_on;

/// Whether a tour named `name` runs on ISO weekday `weekday` (1 = Monday, 7 = Sunday).
///
/// The days come from the words of the name: `Mo-Fr`, `Mo-Do`, `Mo-Sa`, `Fr`, `Sa`, `So`, joined
/// by `+` or spaces. A name with none of them falls back to [`line_runs_on`] on the name, so a
/// tour named `Samstag 3` runs on Saturdays and a tour named `T1` on every day.
#[must_use]
pub fn tour_runs_on(name: &str, weekday: u32) -> bool {
    let n = name.to_lowercase();
    let mut days = Vec::new();
    for word in n.split(|c: char| !c.is_alphanumeric() && c != '-') {
        match word {
            "mo-fr" => days.extend(1..=5),
            "mo-do" => days.extend(1..=4),
            "mo-sa" => days.extend(1..=6),
            "fr" => days.push(5),
            "sa" => days.push(6),
            "so" => days.push(7),
            _ => {}
        }
    }
    if days.is_empty() {
        line_runs_on(&n, weekday)
    } else {
        days.contains(&weekday)
    }
}
