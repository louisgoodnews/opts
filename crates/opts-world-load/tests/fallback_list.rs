//! The fallback list (OPTS-078 item 4): every entry names a road `.bus` vehicle. The load-time
//! gate (`traffic/ai_script/fallback.rs`) ignores any other line, so a `.ovh` entry would be
//! inert without anyone noticing. The 14 `.bus` entries are the 14 listed road vehicles of
//! M-0103.

const LIST: &str = include_str!("../../../docs/dev/ai-response-fallback.txt");

fn entries() -> Vec<&'static str> {
    LIST.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect()
}

#[test]
fn every_entry_of_the_fallback_list_is_a_road_bus_file() {
    let inert: Vec<&str> = entries()
        .into_iter()
        .filter(|e| !e.to_ascii_lowercase().ends_with(".bus"))
        .collect();
    assert!(
        inert.is_empty(),
        "entries the gate ignores (not a road .bus): {inert:?}"
    );
}

#[test]
fn the_fallback_list_names_the_fourteen_listed_road_vehicles() {
    assert_eq!(entries().len(), 14);
}
