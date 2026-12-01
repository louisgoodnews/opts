//! The text of the hover label, built from the scheduled bus record: its line, its destination and
//! its course (the stops with their scheduled times, the next stop marked). Names are as the map
//! files give them.

use opts_world_load::traffic::ScheduledBus;

/// The field names of the label, from the localisation.
pub struct BusWords<'a> {
    /// The name of the line field.
    pub line: &'a str,
    /// The name of the destination field.
    pub destination: &'a str,
    /// The name of the course field.
    pub course: &'a str,
}

/// Seconds in a day: a run past midnight has times above it, shown wrapped.
const DAY_S: u32 = 86_400;

/// The clock of `s` seconds after midnight as `HH:MM`.
#[must_use]
pub fn clock_text(s: f32) -> String {
    let secs = (s.max(0.0).round() as u32) % DAY_S;
    format!("{:02}:{:02}", secs / 3600, secs % 3600 / 60)
}

/// The label of a bus: the line, the destination, then one row per stop of the course. The stop the
/// bus is at or heading to starts with `>`; a stop without a name in the map files shows its id.
#[must_use]
pub fn bus_label(bus: &ScheduledBus, words: &BusWords) -> String {
    let mut rows = vec![
        format!("{}: {}", words.line, bus.line),
        format!("{}: {}", words.destination, bus.destination),
        format!("{}:", words.course),
    ];
    rows.extend(bus.course.iter().enumerate().map(|(i, stop)| {
        let mark = if i == bus.next_stop { ">" } else { " " };
        let name = if stop.name.is_empty() {
            format!("#{}", stop.station_id)
        } else {
            stop.name.clone()
        };
        format!("{mark} {} {name}", clock_text(stop.arrival_s))
    }));
    rows.join("\n")
}
